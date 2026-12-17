#[cfg(feature = "debug-menu")]
mod debug_menu;
mod replay_review;
mod scenario_menu;

pub use replay_review::ReplayReview;
pub use rrmj_app::ActionMenu;

use std::io;
use std::path::PathBuf;
use std::time::Duration;

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use rrmj_core::action::Action;
use rrmj_core::agent::PlayerView;
use rrmj_core::event::Event as GameEvent;
use rrmj_core::state::HandPhase;

use crate::error::AppError;
use crate::settings::Settings;
use crate::ui::input::{self, BindAction, Key, Keybinds};
use crate::ui::{self, Flow};
use crate::utils::unix_timestamp_string;
use rrmj_app::recordings::{self, Library, RecordingEntry};
use rrmj_app::scenarios;

use crate::draw;
use crate::screens::hand_result::{self, HandResult};
use crate::screens::main_menu::{self, Item as MainMenuItem, MainMenu};
use crate::screens::match_over::{self, MatchOver};
use crate::screens::new_game::{self, NewGame};
use crate::screens::path_prompt::{self, PathPrompt, Purpose};
use crate::screens::pause::{self, Pause};
use crate::screens::recommendations::{self, Recommendations};
use crate::screens::recordings::{self as recordings_screen, Kind as RecordingsKind, Recordings};
use crate::screens::resume::{self, Kind as ResumeKind, Resume};
use crate::screens::scenarios::{self as scenarios_screen, Scenarios, Source};
use crate::screens::scores::{self, Scores};
use crate::screens::settings::view_model::Files as SettingsFiles;
use crate::screens::settings::{self as settings_screen, Prefs, SettingsScreen};
use crate::screens::table::view_model::TableData;
use crate::screens::table::{self, Table};
use rrmj_app::TimerKind;
use rrmj_app::text::{self, describe_event, format_decision_timer};
use rrmj_app::{Match, MatchSetup, ResumeSetup, SystemClock};
use rrmj_core::game::GamePhase;
use rrmj_core::replay::GameStatus;
use rrmj_ratatui_ui::tokens::theme::Theme;

/// Runs the game until the player quits: checks for a terminal before anything is drawn,
/// then runs [`App`] on it and restores it.
///
/// # Errors
///
/// [`AppError::NoTerminal`] when standard input or output isn't a terminal;
/// [`AppError::Terminal`] when the terminal fails (an interrupted read is a quit).
pub fn run(settings: Settings) -> Result<(), AppError> {
    use std::io::IsTerminal;

    tracing::debug!(rules = ?settings.rules_config(), "starting");
    if !(io::stdin().is_terminal() && io::stdout().is_terminal()) {
        return Err(AppError::NoTerminal);
    }
    let clock = SystemClock::start();
    let mut app = App::new(settings);
    let mut terminal = ratatui::init();
    let result = ui::run(&mut app, &mut input::Terminal, &clock, &mut |app: &App| {
        terminal.draw(|frame| app.draw(frame)).map(|_| ())
    });
    ratatui::restore();
    match result {
        Err(err) if err.kind() == io::ErrorKind::Interrupted => Ok(()),
        outcome => Ok(outcome?),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    MainMenu,
    Table,
    ReplayReview,
}

/// A form open over the menu.
#[derive(Debug, Clone)]
pub enum Dialog {
    /// The new-game form.
    NewGame(NewGame),
    /// The seat picker before playing on from a recording (boxed: it holds the recording).
    Resume(Box<Resume>),
    /// The preferences.
    Settings(SettingsScreen),
    /// The path of a scenario to import into `source`'s list.
    Import {
        /// The prompt.
        prompt: PathPrompt,
        /// The list it imports into.
        source: Source,
    },
}

/// An overlay over the table; the match holds while one is open.
#[derive(Debug, Clone)]
pub enum Overlay {
    /// The pause menu.
    Pause(Pause),
    /// Where to save the match, over the pause menu.
    Save {
        /// The pause menu under the prompt, as it was.
        pause: Pause,
        /// The prompt.
        prompt: PathPrompt,
    },
    /// The standings.
    Scores(Scores),
    /// Ways the human's hand could win.
    Recommendations(Recommendations),
    /// How the hand ended.
    HandResult(HandResult),
    /// The final scores.
    MatchOver(MatchOver),
}

/// The menu screen under the main menu's dialogs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Menu {
    /// The main menu.
    Main(MainMenu),
    /// The saves or the replays.
    Recordings(Recordings),
    /// Scenario packs.
    Scenarios(Scenarios),
}

/// Top-level application state.
pub struct App {
    screen: Screen,
    settings: Settings,
    /// The menu screen shown while no match or replay is.
    menu: Menu,
    /// The form open over the menu, if any.
    dialog: Option<Dialog>,
    replay_review: Option<ReplayReview>,
    /// The match in play.
    session: Option<Match>,
    /// The clock time the app was last brought up to, by the loop.
    now: Duration,
    /// What the human is choosing at the table.
    table: Table,
    /// The overlay open over the table, if any.
    overlay: Option<Overlay>,
    /// The final scores, shown once the last hand's result is closed.
    match_over_next: Option<[i32; 4]>,
    help_open: bool,
    rules_open: bool,
    rules_scroll: usize,
    status: String,
    quit: bool,
    /// Leave request waiting for its confirming second press.
    leave_armed: Option<Leave>,
    /// `leave_armed` as it was before the key being handled.
    leave_armed_before_key: Option<Leave>,
}

/// Ways to leave a match in progress.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Leave {
    MainMenu,
    Quit,
}

impl App {
    pub fn new(settings: Settings) -> Self {
        Self {
            screen: Screen::MainMenu,
            settings,
            menu: Menu::Main(MainMenu::default()),
            dialog: None,
            replay_review: None,
            session: None,
            now: Duration::ZERO,
            table: Table::default(),
            overlay: None,
            match_over_next: None,
            help_open: false,
            rules_open: false,
            rules_scroll: 0,
            status: String::new(),
            quit: false,
            leave_armed: None,
            leave_armed_before_key: None,
        }
    }

    /// Draws the whole terminal: the screen, its overlays and the status line.
    pub fn draw(&self, frame: &mut ratatui::Frame) {
        draw::draw(frame, self, &self.theme());
    }

    /// A failed action, load or file operation is shown on the status line
    /// and logged; it never ends the session (only terminal I/O errors do).
    fn report_error(&mut self, result: Result<(), AppError>) {
        if let Err(err) = result {
            tracing::error!("{err}");
            self.status = format!("Error: {err}");
        }
    }

    fn tick_cpu(&mut self) -> Result<(), AppError> {
        if self.screen != Screen::Table || self.overlay.is_some() {
            return Ok(());
        }
        let now = self.now;
        let Some(session) = self.session.as_mut() else {
            return Ok(());
        };
        let events = session.step_cpus(now)?;
        self.on_game_events(&events);
        Ok(())
    }

    fn tick_action_timers(&mut self) -> Result<(), AppError> {
        let covered = self.screen != Screen::Table
            || self.overlay.is_some()
            || self.help_open
            || self.rules_open;
        let now = self.now;
        let Some(session) = self.session.as_mut() else {
            return Ok(());
        };
        if covered {
            session.hold();
            return Ok(());
        }
        let events = session.run_decision(now)?;
        if !events.is_empty() {
            self.table.reset();
        }
        self.on_game_events(&events);
        Ok(())
    }

    fn apply_human_action(&mut self, action: Action) -> Result<(), AppError> {
        let Some(session) = self.session.as_mut() else {
            return Ok(());
        };
        let events = session.act_pending(action)?;
        self.on_game_events(&events);
        self.table.reset();
        Ok(())
    }

    fn open_pause_menu(&mut self) {
        self.overlay = Some(Overlay::Pause(Pause::default()));
        if let Some(session) = self.session.as_mut() {
            session.hold();
        }
    }

    /// Closes every overlay, the final scores waiting their turn too.
    fn clear_overlays(&mut self) {
        self.overlay = None;
        self.match_over_next = None;
    }

    fn return_to_main_menu(&mut self) {
        self.session = None;
        self.clear_overlays();
        self.screen = Screen::MainMenu;
        self.menu = Menu::Main(MainMenu::default());
        self.table.reset();
        self.status = "Returned to main menu".into();
    }

    /// True while a match is running with progress not yet in a save file.
    fn has_unsaved_match(&self) -> bool {
        self.session
            .as_ref()
            .is_some_and(Match::has_unsaved_progress)
    }

    /// Leave the match (main menu or quit). With unsaved progress the first
    /// press only warns; pressing the same key again confirms.
    fn leave_match(&mut self, leave: Leave) {
        if self.has_unsaved_match() && self.leave_armed_before_key != Some(leave) {
            self.leave_armed = Some(leave);
            let key = match leave {
                Leave::MainMenu => crate::ui::input::format_chord(
                    self.settings.keybinds.chord(BindAction::MainMenu),
                ),
                Leave::Quit => {
                    crate::ui::input::format_chord(self.settings.keybinds.chord(BindAction::Quit))
                }
            };
            self.status = format!(
                "Unsaved match will be lost — press {key} again to leave (save from the pause menu)"
            );
            return;
        }
        match leave {
            Leave::MainMenu => self.return_to_main_menu(),
            Leave::Quit => self.quit = true,
        }
    }

    fn default_export_path(&self) -> PathBuf {
        let library = self.library();
        self.session
            .as_ref()
            .map(|session| session.default_save_path(&library))
            .unwrap_or_else(|| library.path_for("match-0"))
    }

    /// Hands `key` to the open overlay and acts on what it asks for.
    fn handle_overlay(&mut self, key: KeyEvent) -> Result<(), AppError> {
        let key = Key::new(key.code, key.modifiers);
        let keys = &self.settings.keybinds;
        match &mut self.overlay {
            None => {}
            Some(Overlay::Pause(pause)) => match pause.key(key, keys) {
                pause::Outcome::Stay => {}
                pause::Outcome::Resume => self.overlay = None,
                pause::Outcome::Save => {
                    let pause = *pause;
                    let prompt = PathPrompt::new(Purpose::Save, &self.default_export_path());
                    self.overlay = Some(Overlay::Save { pause, prompt });
                }
                pause::Outcome::MainMenu => self.leave_match(Leave::MainMenu),
                pause::Outcome::Quit => self.leave_match(Leave::Quit),
            },
            Some(Overlay::Save { pause, prompt }) => {
                let pause = *pause;
                let outcome = prompt.key(key, keys);
                self.save_match(outcome, pause);
            }
            Some(Overlay::Scores(scores)) => match scores.key(key, keys) {
                scores::Outcome::Stay => {}
                scores::Outcome::Close => self.overlay = None,
                scores::Outcome::Quit => {
                    self.overlay = None;
                    self.leave_match(Leave::Quit);
                }
            },
            Some(Overlay::Recommendations(list)) => match list.key(key, keys) {
                recommendations::Outcome::Stay => {}
                recommendations::Outcome::Close => self.overlay = None,
                recommendations::Outcome::Quit => {
                    self.overlay = None;
                    self.leave_match(Leave::Quit);
                }
            },
            Some(Overlay::HandResult(result)) => match result.key(key, keys) {
                hand_result::Outcome::Stay => {}
                hand_result::Outcome::Continue => {
                    self.overlay = self
                        .match_over_next
                        .take()
                        .map(|scores| Overlay::MatchOver(MatchOver::new(scores)));
                    self.table.reset();
                }
                hand_result::Outcome::MainMenu => self.leave_match(Leave::MainMenu),
                hand_result::Outcome::Quit => self.leave_match(Leave::Quit),
            },
            Some(Overlay::MatchOver(over)) => match over.key(key, keys) {
                match_over::Outcome::Stay => {}
                match_over::Outcome::Close => self.return_to_main_menu(),
                match_over::Outcome::MainMenu => self.leave_match(Leave::MainMenu),
                match_over::Outcome::Quit => self.leave_match(Leave::Quit),
            },
        }
        Ok(())
    }

    /// Acts on what the save prompt over `pause` asks for: a path saves the match there
    /// and goes back to the pause menu; a failure leaves the prompt open with the error.
    fn save_match(&mut self, outcome: path_prompt::Outcome, pause: Pause) {
        let path = match outcome {
            path_prompt::Outcome::Stay => return,
            path_prompt::Outcome::Cancel => {
                self.overlay = Some(Overlay::Pause(pause));
                return;
            }
            path_prompt::Outcome::Confirm(path) => path,
        };
        if path.is_empty() {
            self.status = "Enter a file path to save".into();
            return;
        }
        let home = self.settings.locations.home.as_deref();
        let path = recordings::with_extension(crate::paths::resolve_user_path(&path, home));
        let Some(session) = self.session.as_mut() else {
            self.overlay = Some(Overlay::Pause(pause));
            self.status = "No match to save".into();
            return;
        };
        match session.save(&path, &unix_timestamp_string()) {
            Ok(()) => {
                self.status = format!("Saved to {}", path.display());
                self.overlay = Some(Overlay::Pause(pause));
            }
            Err(err) => self.status = format!("Save failed: {err}"),
        }
    }

    /// Draws the open overlay, if any, over the table.
    pub fn draw_overlay(&self, frame: &mut ratatui::Frame, theme: &Theme) {
        let keys = &self.settings.keybinds;
        match &self.overlay {
            None => {}
            Some(Overlay::Pause(pause)) => pause.draw(keys, theme, frame),
            Some(Overlay::Save { pause, prompt }) => {
                pause.draw(keys, theme, frame);
                prompt.draw(keys, theme, frame);
            }
            Some(Overlay::Scores(scores)) => {
                if let Some(view) = self.player_view() {
                    scores.draw(&view, keys, theme, frame);
                }
            }
            Some(Overlay::Recommendations(list)) => list.draw(keys, theme, frame),
            Some(Overlay::HandResult(result)) => result.draw(keys, theme, frame),
            Some(Overlay::MatchOver(over)) => over.draw(keys, theme, frame),
        }
    }

    fn library(&self) -> Library {
        Library::new(self.settings.resolved_recordings_dir())
    }

    fn finalize_finished_match(&mut self) {
        let library = self.library();
        if let Some(session) = self.session.as_mut() {
            // The handle is dropped: a failure is logged by the writer.
            let _ = session.write_replay(&library, &unix_timestamp_string());
        }
    }

    fn handle_key(&mut self, key: KeyEvent) -> Result<(), AppError> {
        // A leave request stays armed only for the very next key.
        self.leave_armed_before_key = self.leave_armed.take();

        let over_play = matches!(
            self.overlay,
            Some(
                Overlay::Pause(_)
                    | Overlay::Save { .. }
                    | Overlay::Scores(_)
                    | Overlay::Recommendations(_)
            )
        );
        if over_play {
            return self.handle_overlay(key);
        }
        if self.help_open {
            return self.handle_help_key(key);
        }
        if self.rules_open {
            return self.handle_rules_key(key);
        }
        if self.dialog.is_some() {
            return self.handle_dialog(key);
        }

        let action = self.settings.keybinds.action_for(&key);
        if matches!(action, Some(BindAction::Help)) {
            self.help_open = true;
            return Ok(());
        }
        let rules_hotkey = matches!(action, Some(BindAction::RulesReference))
            || (key.code == KeyCode::Char('y') && key.modifiers == KeyModifiers::empty());
        if rules_hotkey {
            self.rules_open = true;
            self.rules_scroll = 0;
            return Ok(());
        }
        if matches!(action, Some(BindAction::Scores))
            && self.screen == Screen::Table
            && self.overlay.is_none()
        {
            self.overlay = Some(Overlay::Scores(Scores));
            return Ok(());
        }
        if matches!(action, Some(BindAction::Recommendations))
            && self.is_human_pending()
            && self.overlay.is_none()
            && let Some(session) = self.session.as_ref()
        {
            let candidates = session.game().recommendations(session.human_seat(), 8);
            self.overlay = Some(Overlay::Recommendations(Recommendations::new(candidates)));
            return Ok(());
        }

        match self.screen {
            Screen::MainMenu => self.handle_menu(key),
            Screen::Table => self.handle_table(&key),
            Screen::ReplayReview => self.handle_replay_review_key(&key, action),
        }
    }

    fn handle_help_key(&mut self, key: KeyEvent) -> Result<(), AppError> {
        let action = self.settings.keybinds.action_for(&key);
        if matches!(
            action,
            Some(BindAction::Help) | Some(BindAction::Back) | Some(BindAction::Quit)
        ) {
            self.help_open = false;
        }
        Ok(())
    }

    fn handle_rules_key(&mut self, key: KeyEvent) -> Result<(), AppError> {
        let action = self.settings.keybinds.action_for(&key);
        let close = matches!(
            action,
            Some(BindAction::RulesReference) | Some(BindAction::Back) | Some(BindAction::Quit)
        ) || (key.code == KeyCode::Char('y') && key.modifiers == KeyModifiers::empty());
        if close {
            self.rules_open = false;
            return Ok(());
        }
        let page = 12usize;
        match key.code {
            KeyCode::Up => {
                self.rules_scroll = self.rules_scroll.saturating_sub(1);
            }
            KeyCode::Down => {
                let max = draw::rules_line_count().saturating_sub(1);
                self.rules_scroll = (self.rules_scroll + 1).min(max);
            }
            KeyCode::PageUp => {
                self.rules_scroll = self.rules_scroll.saturating_sub(page);
            }
            KeyCode::PageDown => {
                let max = draw::rules_line_count().saturating_sub(1);
                self.rules_scroll = (self.rules_scroll + page).min(max);
            }
            _ => {}
        }
        Ok(())
    }

    /// Hands `key` to the menu screen and acts on what it asks for.
    fn handle_menu(&mut self, key: KeyEvent) -> Result<(), AppError> {
        let key = Key::new(key.code, key.modifiers);
        let keys = &self.settings.keybinds;
        match &mut self.menu {
            Menu::Main(menu) => match menu.key(key, keys) {
                main_menu::Outcome::Stay => Ok(()),
                main_menu::Outcome::Chosen(item) => self.choose(item),
                main_menu::Outcome::Quit => {
                    self.leave_match(Leave::Quit);
                    Ok(())
                }
            },
            Menu::Recordings(list) => {
                let kind = list.kind();
                match list.key(key, keys) {
                    recordings_screen::Outcome::Stay => Ok(()),
                    recordings_screen::Outcome::Back => {
                        self.menu = Menu::Main(MainMenu::at(kind.item()));
                        Ok(())
                    }
                    recordings_screen::Outcome::Open(entry) => match kind {
                        RecordingsKind::Saves => self.open_load_seat_picker(entry),
                        RecordingsKind::Replays => self.open_replay_review(entry),
                    },
                    recordings_screen::Outcome::Quit => {
                        self.leave_match(Leave::Quit);
                        Ok(())
                    }
                }
            }
            Menu::Scenarios(list) => {
                let source = list.source().clone();
                match list.key(key, keys) {
                    scenarios_screen::Outcome::Stay => Ok(()),
                    scenarios_screen::Outcome::Back => {
                        self.menu = Menu::Main(MainMenu::at(source.item()));
                        Ok(())
                    }
                    scenarios_screen::Outcome::Import => {
                        self.open_import_scenario(source);
                        Ok(())
                    }
                    scenarios_screen::Outcome::Open(entry) => match source {
                        Source::Player(_) => self.open_scenario_seat_picker(entry),
                        #[cfg(feature = "debug-menu")]
                        Source::Debug => self.open_debug_seat_picker(entry),
                    },
                    scenarios_screen::Outcome::Quit => {
                        self.leave_match(Leave::Quit);
                        Ok(())
                    }
                }
            }
        }
    }

    /// Acts on the main menu's `item`.
    fn choose(&mut self, item: MainMenuItem) -> Result<(), AppError> {
        match item {
            MainMenuItem::NewGame => {
                self.dialog = Some(Dialog::NewGame(NewGame::new(
                    self.settings.default_difficulty,
                    self.settings.human_seat,
                    self.settings.timers(),
                )));
            }
            MainMenuItem::Saves => self.open_recordings(RecordingsKind::Saves)?,
            MainMenuItem::Replays => self.open_recordings(RecordingsKind::Replays)?,
            MainMenuItem::Scenarios => {
                let dir = self.settings.resolved_scenarios_dir();
                self.open_scenarios(Source::Player(dir))?;
            }
            #[cfg(feature = "debug-menu")]
            MainMenuItem::Debug => self.open_scenarios(Source::Debug)?,
            MainMenuItem::Settings => {
                self.dialog = Some(Dialog::Settings(SettingsScreen::new(self.prefs())));
            }
            MainMenuItem::Exit => self.leave_match(Leave::Quit),
        }
        Ok(())
    }

    /// Lists the saves or the replays.
    fn open_recordings(&mut self, kind: RecordingsKind) -> Result<(), AppError> {
        let entries = self.library().list(kind.status())?;
        self.status = if entries.is_empty() {
            match kind {
                RecordingsKind::Saves => "No in-progress saves found".into(),
                RecordingsKind::Replays => "No finished replays found".into(),
            }
        } else {
            String::new()
        };
        self.menu = Menu::Recordings(Recordings::new(kind, entries));
        Ok(())
    }

    /// Lists the scenarios of `source`.
    fn open_scenarios(&mut self, source: Source) -> Result<(), AppError> {
        let dir = match &source {
            Source::Player(dir) => dir.clone(),
            #[cfg(feature = "debug-menu")]
            Source::Debug => crate::paths::bundled_debug_scenarios_dir(),
        };
        let entries = scenarios::list(&dir)?;
        self.status = if !entries.is_empty() {
            String::new()
        } else if matches!(source, Source::Player(_)) {
            format!("No scenarios in {} (press i to import)", dir.display())
        } else {
            format!("No scenarios in {}", dir.display())
        };
        self.menu = Menu::Scenarios(Scenarios::new(source, entries));
        Ok(())
    }

    /// The menu screen shown while no match or replay is.
    pub fn menu(&self) -> &Menu {
        &self.menu
    }

    /// Draws the menu screen.
    pub fn draw_menu(&self, frame: &mut ratatui::Frame, theme: &Theme) {
        let keys = &self.settings.keybinds;
        match &self.menu {
            Menu::Main(menu) => menu.draw(keys, theme, frame),
            Menu::Recordings(list) => list.draw(keys, theme, frame),
            Menu::Scenarios(list) => list.draw(keys, theme, frame),
        }
    }

    fn open_replay_review(&mut self, entry: RecordingEntry) -> Result<(), AppError> {
        let recording = recordings::read(&entry.path)?;
        let title = recording
            .meta
            .title
            .clone()
            .unwrap_or_else(|| entry.label.clone());
        let step_delay_ms = rrmj_app::prefs::normalize_cpu(
            recording
                .cpu_step_delay_ms
                .unwrap_or(self.settings.cpu_step_delay_ms),
        );
        let playback = rrmj_app::Playback::new(recording, step_delay_ms)?;
        self.replay_review = Some(ReplayReview::new(entry, playback));
        self.screen = Screen::ReplayReview;
        self.status = format!("Replay: {title}");
        Ok(())
    }

    fn close_replay_review(&mut self) {
        self.replay_review = None;
        self.screen = Screen::MainMenu;
    }

    fn tick_replay(&mut self) -> Result<(), AppError> {
        if self.screen != Screen::ReplayReview {
            return Ok(());
        }
        let visible = 12usize;
        let now = self.now;
        if let Some(review) = self.replay_review.as_mut() {
            review.playback.tick(now)?;
            review.sync_event_scroll_to_cursor(visible);
            self.status = review.status();
        }
        Ok(())
    }

    fn handle_replay_review_key(
        &mut self,
        key: &KeyEvent,
        action: Option<BindAction>,
    ) -> Result<(), AppError> {
        if self.settings.keybinds.is_bound(key, BindAction::Back) {
            self.close_replay_review();
            return Ok(());
        }
        if matches!(action, Some(BindAction::Quit)) {
            self.leave_match(Leave::Quit);
            return Ok(());
        }
        let page = 8isize;
        let visible = 12usize;
        let Some(review) = self.replay_review.as_mut() else {
            return Ok(());
        };

        if key.code == KeyCode::Char(' ') {
            review.playback.toggle(self.now);
            return Ok(());
        }
        if let KeyCode::Char(seat @ ('1'..='4')) = key.code {
            review.set_view_seat((seat as u8 - b'1') as usize);
            return Ok(());
        }

        match action {
            Some(BindAction::TilePrev) => review.playback.step_back()?,
            Some(BindAction::TileNext) => review.playback.step_forward()?,
            Some(BindAction::MenuCycle) => review.cycle_view_seat(),
            Some(BindAction::MenuUp) => review.scroll_events(-1, visible),
            Some(BindAction::MenuDown) => review.scroll_events(1, visible),
            _ => match key.code {
                KeyCode::Home => review.playback.seek_start()?,
                KeyCode::End => review.playback.seek_end()?,
                KeyCode::Char('n') => review.playback.seek_next_hand()?,
                KeyCode::Char('b') => review.playback.seek_prev_hand()?,
                KeyCode::PageUp => review.scroll_events(-page, visible),
                KeyCode::PageDown => review.scroll_events(page, visible),
                _ => {}
            },
        }
        review.sync_event_scroll_to_cursor(visible);
        self.status = review.status();
        Ok(())
    }

    fn open_load_seat_picker(&mut self, entry: RecordingEntry) -> Result<(), AppError> {
        let recording = recordings::read(&entry.path)?;
        if recording.game_status != GameStatus::InProgress {
            self.status = "Only in-progress saves can be loaded".into();
            return Ok(());
        }
        if recording.game_phase == GamePhase::Ended {
            self.status = "Save is already finished".into();
            return Ok(());
        }
        let setup = ResumeSetup::new(
            entry,
            recording,
            self.settings.human_seat,
            self.settings.timers(),
        );
        self.dialog = Some(Dialog::Resume(Box::new(Resume::new(
            ResumeKind::Save,
            setup,
        ))));
        Ok(())
    }

    /// Hands `key` to the open form and acts on what it asks for.
    fn handle_dialog(&mut self, key: KeyEvent) -> Result<(), AppError> {
        let key = Key::new(key.code, key.modifiers);
        let keys = &self.settings.keybinds;
        match &mut self.dialog {
            None => Ok(()),
            Some(Dialog::NewGame(form)) => match form.key(key, keys) {
                new_game::Outcome::Stay => Ok(()),
                new_game::Outcome::Back => {
                    self.dialog = None;
                    Ok(())
                }
                new_game::Outcome::Start => match self.dialog.take() {
                    Some(Dialog::NewGame(form)) => self.start_match(form.into_setup()),
                    _ => Ok(()),
                },
                new_game::Outcome::Quit => {
                    self.leave_match(Leave::Quit);
                    Ok(())
                }
            },
            Some(Dialog::Resume(picker)) => match picker.key(key, keys) {
                resume::Outcome::Stay => Ok(()),
                resume::Outcome::Back => {
                    self.dialog = None;
                    Ok(())
                }
                resume::Outcome::Start => match self.dialog.take() {
                    Some(Dialog::Resume(picker)) => {
                        let kind = picker.kind();
                        let setup = (*picker).into_setup();
                        match kind {
                            ResumeKind::Save => self.confirm_load_game(setup),
                            ResumeKind::Scenario => self.confirm_scenario_launch(setup),
                            #[cfg(feature = "debug-menu")]
                            ResumeKind::Debug => self.confirm_debug_scenario(setup),
                        }
                    }
                    _ => Ok(()),
                },
                resume::Outcome::Quit => {
                    self.leave_match(Leave::Quit);
                    Ok(())
                }
            },
            Some(Dialog::Import { prompt, source }) => {
                let source = source.clone();
                let outcome = prompt.key(key, keys);
                self.import_scenario(outcome, source)
            }
            Some(Dialog::Settings(screen)) => match screen.key(key, keys) {
                settings_screen::Outcome::Stay => Ok(()),
                settings_screen::Outcome::Changed => {
                    let prefs = screen.prefs().clone();
                    self.apply_prefs(prefs);
                    Ok(())
                }
                settings_screen::Outcome::Close => {
                    self.settings.save_config()?;
                    self.dialog = None;
                    Ok(())
                }
                settings_screen::Outcome::Quit => {
                    self.leave_match(Leave::Quit);
                    Ok(())
                }
            },
        }
    }

    /// The preferences the Settings screen changes, as they stand.
    fn prefs(&self) -> Prefs {
        let s = &self.settings;
        Prefs {
            theme: s.theme.clone(),
            rules_profile: s.rules_profile,
            default_difficulty: s.default_difficulty,
            human_seat: s.human_seat,
            cpu_step_delay_ms: s.cpu_step_delay_ms,
            turn_timer_ms: s.turn_timer_ms,
            response_timer_ms: s.response_timer_ms,
        }
    }

    /// Takes on `prefs` from the Settings screen: they apply at once (the theme too).
    fn apply_prefs(&mut self, prefs: Prefs) {
        let s = &mut self.settings;
        s.theme = prefs.theme;
        s.rules_profile = prefs.rules_profile;
        s.default_difficulty = prefs.default_difficulty;
        s.human_seat = prefs.human_seat;
        s.cpu_step_delay_ms = prefs.cpu_step_delay_ms;
        s.turn_timer_ms = prefs.turn_timer_ms;
        s.response_timer_ms = prefs.response_timer_ms;
    }

    /// Draws the open form, if any.
    pub fn draw_dialog(&self, frame: &mut ratatui::Frame, theme: &Theme) {
        let keys = &self.settings.keybinds;
        match &self.dialog {
            None => {}
            Some(Dialog::NewGame(form)) => form.draw(keys, theme, frame),
            Some(Dialog::Resume(picker)) => picker.draw(keys, theme, frame),
            Some(Dialog::Import { prompt, .. }) => prompt.draw(keys, theme, frame),
            Some(Dialog::Settings(screen)) => {
                let files = SettingsFiles {
                    config: self.settings.config_path.as_deref(),
                    keybinds: &self.settings.keybinds_path,
                };
                screen.draw(files, keys, theme, frame);
            }
        }
    }

    /// Whether the seat picker for a save or a scenario is open.
    pub fn resume_open(&self) -> bool {
        matches!(&self.dialog, Some(Dialog::Resume(picker)) if matches!(picker.kind(), ResumeKind::Save | ResumeKind::Scenario))
    }

    fn confirm_load_game(&mut self, load: ResumeSetup) -> Result<(), AppError> {
        let human = load.selected_seat;
        let saved_human_seat = load.saved_human_seat;
        let using_saved = load.using_saved_seat();
        let status = if using_saved {
            format!("Loaded save as {}", text::seat_name(human))
        } else {
            format!(
                "Loaded save as {} (saved seat was {})",
                text::seat_name(human),
                text::seat_name(saved_human_seat)
            )
        };
        if load.recording.game_status != GameStatus::InProgress {
            self.status = "Only in-progress saves can be loaded".into();
            return Ok(());
        }
        if load.recording.game_phase == GamePhase::Ended {
            self.status = "Save is already finished".into();
            return Ok(());
        }
        self.session = Some(Match::resume_save(load)?);
        self.table.reset();
        self.clear_overlays();
        self.screen = Screen::Table;
        self.status = status;
        self.settle_loaded_game()
    }

    /// A loaded game may stop where nobody can act: its hand already ended
    /// (scenario fixtures) or the whole match did. Show that result and move
    /// the match on, so the table never waits on nothing.
    fn settle_loaded_game(&mut self) -> Result<(), AppError> {
        let Some(session) = self.session.as_mut() else {
            return Ok(());
        };
        if session.game().is_ended() {
            self.overlay = Some(Overlay::MatchOver(MatchOver::new(*session.game().scores())));
            return Ok(());
        }
        let Some((reason, events)) = session.settle()? else {
            return Ok(());
        };
        self.on_game_events(&events);
        let summary = text::summary_from_end_reason(&reason);
        self.overlay = Some(Overlay::HandResult(HandResult::new(summary)));
        Ok(())
    }

    fn start_match(&mut self, setup: MatchSetup) -> Result<(), AppError> {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(1);
        self.session = Some(Match::new(&setup, self.settings.rules_config(), seed)?);
        self.table.reset();
        self.clear_overlays();
        self.screen = Screen::Table;
        self.status = "Match started (pause menu to save)".into();
        Ok(())
    }

    fn handle_table(&mut self, key: &KeyEvent) -> Result<(), AppError> {
        if self.overlay.is_some() {
            return self.handle_overlay(*key);
        }
        let menu = self.current_action_menu();
        let human_turn = self.is_human_turn();
        let key = Key::new(key.code, key.modifiers);
        match self
            .table
            .key(key, &self.settings.keybinds, &menu, human_turn)
        {
            table::Outcome::Stay => Ok(()),
            table::Outcome::Act(action) => self.apply_human_action(action),
            table::Outcome::Pause => {
                self.open_pause_menu();
                Ok(())
            }
            table::Outcome::MainMenu => {
                self.leave_match(Leave::MainMenu);
                Ok(())
            }
            table::Outcome::Quit => {
                self.leave_match(Leave::Quit);
                Ok(())
            }
        }
    }

    /// What the human's seat sees, while a match is on.
    pub fn player_view(&self) -> Option<PlayerView> {
        let session = self.session.as_ref()?;
        Some(PlayerView::from_game(session.game(), session.human_seat()))
    }

    /// Draws the match in play.
    pub fn draw_table(&self, frame: &mut ratatui::Frame, theme: &Theme) {
        let Some(session) = self.session.as_ref() else {
            return;
        };
        let view = PlayerView::from_game(session.game(), session.human_seat());
        let menu = self.current_action_menu();
        let data = TableData {
            view: &view,
            live_remaining: session.game().hand().wall().live_remaining(),
            turn_seat: self.turn_highlight_seat(),
            menu: &menu,
            pending: self.is_human_pending(),
            timer: self.human_decision_timer_label(),
            aka_dora: self.settings.rules_config().aka_dora,
            message: &self.status,
        };
        self.table
            .draw(&data, &self.settings.keybinds, theme, frame);
    }

    fn on_game_events(&mut self, events: &[GameEvent]) {
        if let Some(summary) = text::summary_from_events(events) {
            self.overlay = Some(Overlay::HandResult(HandResult::new(summary)));
        }
        if let Some(GameEvent::GameEnded { scores }) = events
            .iter()
            .find(|e| matches!(e, GameEvent::GameEnded { .. }))
        {
            if matches!(self.overlay, Some(Overlay::HandResult(_))) {
                self.match_over_next = Some(*scores);
            } else {
                self.overlay = Some(Overlay::MatchOver(MatchOver::new(*scores)));
            }
            self.finalize_finished_match();
        }
        if let Some(last) = events.last() {
            self.status = describe_event(last);
        }
    }

    fn is_human_turn(&self) -> bool {
        self.session.as_ref().is_some_and(Match::is_human_turn)
    }

    fn current_action_menu(&self) -> ActionMenu {
        self.session
            .as_ref()
            .map(Match::action_menu)
            .unwrap_or_default()
    }

    // --- accessors for UI ---

    pub const fn screen(&self) -> Screen {
        self.screen
    }

    pub fn keybinds(&self) -> &Keybinds {
        &self.settings.keybinds
    }

    pub fn theme(&self) -> Theme {
        Theme::named(&self.settings.theme)
    }

    pub fn replay_review(&self) -> Option<&ReplayReview> {
        self.replay_review.as_ref()
    }

    pub const fn help_open(&self) -> bool {
        self.help_open
    }

    pub const fn rules_open(&self) -> bool {
        self.rules_open
    }

    pub const fn rules_scroll(&self) -> usize {
        self.rules_scroll
    }

    pub fn is_human_pending(&self) -> bool {
        self.screen == Screen::Table
            && self.is_human_turn()
            && !matches!(self.overlay, Some(Overlay::HandResult(_)))
    }

    /// Whose turn it is on the table (discarder until reaction window closes).
    pub fn turn_highlight_seat(&self) -> Option<usize> {
        let hand = self.session.as_ref()?.game().hand();
        match hand.phase() {
            HandPhase::Reaction => hand.pending_call().map(|call| call.discarder),
            HandPhase::Draw | HandPhase::Discard => Some(hand.current_actor()),
            HandPhase::Ended => None,
        }
    }

    /// Countdown for the human's pending decision (actions bar only).
    pub fn human_decision_timer_label(&self) -> Option<String> {
        if !self.is_human_pending() {
            return None;
        }
        let session = self.session.as_ref()?;
        let phase = session.game().hand().phase();
        if phase == HandPhase::Reaction && self.current_action_menu().is_pass_only() {
            return None;
        }
        let kind = match phase {
            HandPhase::Draw => return None,
            HandPhase::Discard => TimerKind::Turn,
            HandPhase::Reaction => TimerKind::Response,
            HandPhase::Ended => return None,
        };
        session
            .decision_timer(kind, self.now)
            .map(format_decision_timer)
    }
}

#[cfg(test)]
mod tests;

/// The app is the root screen: the loop brings it up to the clock and hands it keys.
impl ui::Screen for App {
    fn update(&mut self, now: Duration) {
        self.now = now;
        let ticked = self
            .tick_cpu()
            .and_then(|()| self.tick_replay())
            .and_then(|()| self.tick_action_timers());
        self.report_error(ticked);
    }

    fn key(&mut self, key: Key, now: Duration) -> Flow {
        if input::is_interrupt(&key) {
            return Flow::Quit;
        }
        self.now = now;
        let handled = self.handle_key(KeyEvent::new(key.code, key.modifiers));
        self.report_error(handled);
        if self.quit {
            Flow::Quit
        } else {
            Flow::Continue
        }
    }
}
