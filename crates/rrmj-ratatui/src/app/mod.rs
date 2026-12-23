#[cfg(feature = "debug-menu")]
mod debug;
mod menus;
mod play;
mod replay;
mod scenarios;

use std::io;
use std::rc::Rc;
use std::thread::JoinHandle;
use std::time::Duration;

use ratatui::crossterm::event::KeyEvent;
use rrmj_i18n::t;

use crate::error::AppError;
use crate::settings::Settings;
use crate::ui::input::{self, BindAction, Key};
use crate::ui::{self, Flow};
use rrmj_app::recordings::Library;

use crate::screens::hand_result::HandResult;
use crate::screens::help::{self, Context as HelpContext, Help};
use crate::screens::main_menu::MainMenu;
use crate::screens::match_over::MatchOver;
use crate::screens::new_game::NewGame;
use crate::screens::path_prompt::PathPrompt;
use crate::screens::pause::Pause;
use crate::screens::recommendations::Recommendations;
use crate::screens::recordings::Recordings;
use crate::screens::replay::Replay;
use crate::screens::resume::Resume;
use crate::screens::rules::content::{self, CheatLine};
use crate::screens::rules::{self, Rules};
use crate::screens::scenarios::{Scenarios, Source};
use crate::screens::scores::Scores;
use crate::screens::settings::SettingsScreen;
use crate::screens::table::Table;
use rrmj_app::{Match, SystemClock};
use rrmj_assets::Cheatsheet;
use rrmj_ratatui_ui::tokens::theme::Theme;

/// Runs the game, with `cheatsheet` as its rules, until the player quits: checks for a terminal before anything is drawn,
/// then runs [`App`] on it and restores it.
///
/// # Errors
///
/// [`AppError::NoTerminal`] when standard input or output isn't a terminal;
/// [`AppError::Terminal`] when the terminal fails (an interrupted read is a quit).
pub fn run(settings: Settings, cheatsheet: &Cheatsheet) -> Result<(), AppError> {
    use std::io::IsTerminal;

    tracing::debug!(rules = ?settings.rules_config(), "starting");
    if !(io::stdin().is_terminal() && io::stdout().is_terminal()) {
        return Err(AppError::NoTerminal);
    }
    let clock = SystemClock::start();
    let mut app = App::new(settings, cheatsheet);
    let mut terminal = ratatui::init();
    let result = ui::run(&mut app, &mut input::Terminal, &clock, &mut |app: &App| {
        terminal.draw(|frame| app.draw(frame)).map(|_| ())
    });
    ratatui::restore();
    // Quitting right after the last hand must not lose its replay.
    let written = app.finish_replay_write();
    match result {
        Err(err) if err.kind() == io::ErrorKind::Interrupted => written,
        outcome => Ok(outcome?).and(written),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    MainMenu,
    Table,
    Replay,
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

/// A reference open over any screen; the match holds while one is open.
#[derive(Debug, Clone)]
pub enum Reference {
    /// The keys.
    Help(Help),
    /// The riichi cheatsheet.
    Rules(Rules),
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
    /// The replay being watched.
    replay: Option<Replay>,
    /// The match in play.
    session: Option<Match>,
    /// The replay of the match that ended last, being written.
    replay_write: Option<JoinHandle<Result<(), rrmj_app::Error>>>,
    /// Where a new match's seed comes from: the wall clock, or a constant in tests.
    new_seed: fn() -> u64,
    /// The clock time the app was last brought up to, by the loop.
    now: Duration,
    /// The dealer of the hand the last event belongs to: the seats' names follow it.
    dealer: usize,
    /// What the human is choosing at the table.
    table: Table,
    /// The overlay open over the table, if any.
    overlay: Option<Overlay>,
    /// The final scores, shown once the last hand's result is closed.
    match_over_next: Option<MatchOver>,
    /// The help or the cheatsheet, over everything else.
    reference: Option<Reference>,
    /// The cheatsheet's lines.
    cheatsheet: Rc<[CheatLine]>,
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
    pub fn new(settings: Settings, cheatsheet: &Cheatsheet) -> Self {
        Self {
            screen: Screen::MainMenu,
            settings,
            menu: Menu::Main(MainMenu::default()),
            dialog: None,
            replay: None,
            session: None,
            replay_write: None,
            new_seed: crate::utils::unix_seconds,
            now: Duration::ZERO,
            dealer: 0,
            table: Table::default(),
            overlay: None,
            match_over_next: None,
            reference: None,
            cheatsheet: content::lines(cheatsheet).into(),
            status: String::new(),
            quit: false,
            leave_armed: None,
            leave_armed_before_key: None,
        }
    }

    pub fn draw(&self, frame: &mut ratatui::Frame) {
        let theme = self.theme();
        let keys = &self.settings.keybinds;
        match self.screen {
            Screen::MainMenu => {
                self.draw_menu(frame, &theme);
                self.draw_dialog(frame, &theme);
            }
            Screen::Table => {
                self.draw_table(frame, &theme);
                self.draw_overlay(frame, &theme);
            }
            Screen::Replay => {
                if let Some(replay) = self.replay.as_ref() {
                    replay.draw(keys, &theme, frame);
                }
            }
        }
        match &self.reference {
            None => {}
            Some(Reference::Help(help)) => help.draw(keys, &theme, frame),
            Some(Reference::Rules(rules)) => rules.draw(keys, &theme, frame),
        }
    }

    /// A failed action, load or file operation is shown on the status line
    /// and logged; it never ends the session (only terminal I/O errors do).
    fn report_error(&mut self, result: Result<(), AppError>) {
        if let Err(err) = result {
            tracing::error!("{err}");
            self.status = t!("status-error", error = err.to_string());
        }
    }

    fn library(&self) -> Library {
        Library::new(self.settings.resolved_recordings_dir())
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
        if self.reference.is_some() {
            self.handle_reference(key);
            return Ok(());
        }
        if self.dialog.is_some() {
            return self.handle_dialog(key);
        }

        // A forward lookup, in this order: a key bound to two of these always does the first.
        let pressed = |action| {
            let key = Key::new(key.code, key.modifiers);
            self.settings.keybinds.pressed(key, action)
        };
        if pressed(BindAction::Help) {
            self.reference = Some(Reference::Help(Help::new(self.help_context())));
            return Ok(());
        }
        if rules::is_its_key(Key::new(key.code, key.modifiers), &self.settings.keybinds) {
            self.reference = Some(Reference::Rules(Rules::new(Rc::clone(&self.cheatsheet))));
            return Ok(());
        }
        if pressed(BindAction::Scores) && self.screen == Screen::Table && self.overlay.is_none() {
            self.overlay = Some(Overlay::Scores(Scores));
            return Ok(());
        }
        if pressed(BindAction::Recommendations)
            && self.is_human_pending()
            && self.overlay.is_none()
            && let Some(session) = self.session.as_ref()
        {
            let candidates = session.game().recommendations(session.human_seat(), 8);
            self.overlay = Some(Overlay::Recommendations(Recommendations::new(
                candidates,
                self.names(),
            )));
            return Ok(());
        }

        match self.screen {
            Screen::MainMenu => self.handle_menu(key),
            Screen::Table => self.handle_table(&key),
            Screen::Replay => self.handle_replay(key),
        }
    }

    /// The screen under the help, whose keys it adds.
    fn help_context(&self) -> HelpContext {
        match (self.screen, &self.menu) {
            (Screen::Table, _) => HelpContext::Table,
            (Screen::Replay, _) => HelpContext::Replay,
            (Screen::MainMenu, Menu::Scenarios(list)) => match list.source() {
                Source::Player(_) => HelpContext::Scenarios,
                #[cfg(feature = "debug-menu")]
                Source::Debug => HelpContext::DebugScenarios,
            },
            (Screen::MainMenu, _) => HelpContext::Menu,
        }
    }

    /// Hands `key` to the open help or cheatsheet.
    fn handle_reference(&mut self, key: KeyEvent) {
        let key = Key::new(key.code, key.modifiers);
        let keys = &self.settings.keybinds;
        let close = match &mut self.reference {
            None => false,
            Some(Reference::Help(help)) => help.key(key, keys) == help::Outcome::Close,
            Some(Reference::Rules(rules)) => rules.key(key, keys) == rules::Outcome::Close,
        };
        if close {
            self.reference = None;
        }
    }

    // --- accessors for UI ---

    pub fn theme(&self) -> Theme {
        Theme::named(&self.settings.theme)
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
            .and_then(|()| self.tick_replay_write())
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
