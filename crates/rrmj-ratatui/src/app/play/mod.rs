//! The match in play: starting or resuming it, the CPUs and the decision timers on the
//! clock, the human's keys at the table, the overlays over it, saving and leaving.

use rrmj_i18n::t;
use std::path::PathBuf;
use std::thread::JoinHandle;

use ratatui::crossterm::event::KeyEvent;
use rrmj_core::action::Action;
use rrmj_core::agent::PlayerView;
use rrmj_core::event::Event as GameEvent;
use rrmj_core::state::HandPhase;

use crate::error::AppError;
use crate::ui::input::{BindAction, Key};
use crate::utils::unix_timestamp_string;
use rrmj_app::recordings::{self};

use crate::screens::hand_result::{self, HandResult};
use crate::screens::main_menu::MainMenu;
use crate::screens::match_over::{self, MatchOver};
use crate::screens::path_prompt::{self, PathPrompt, Purpose};
use crate::screens::pause::{self, Pause};
use crate::screens::recommendations::{self};
use crate::screens::scores::{self};
use crate::screens::table::view_model::TableData;
use crate::screens::table::{self};
use rrmj_app::text::{self, SeatNames, describe_event, format_decision_timer};
use rrmj_app::{ActionMenu, TimerKind};
use rrmj_app::{Match, MatchSetup, ResumeSetup};
use rrmj_core::game::GamePhase;
use rrmj_core::replay::GameStatus;
use rrmj_ratatui_ui::tokens::theme::Theme;

use super::{App, Leave, Menu, Overlay, Screen};

#[cfg(test)]
mod tests;

impl App {
    pub(super) fn tick_cpu(&mut self) -> Result<(), AppError> {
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
    pub(super) fn tick_action_timers(&mut self) -> Result<(), AppError> {
        let covered =
            self.screen != Screen::Table || self.overlay.is_some() || self.reference.is_some();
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
    pub(super) fn apply_human_action(&mut self, action: Action) -> Result<(), AppError> {
        let Some(session) = self.session.as_mut() else {
            return Ok(());
        };
        let events = session.act_pending(action)?;
        self.on_game_events(&events);
        self.table.reset();
        Ok(())
    }
    pub(super) fn open_pause_menu(&mut self) {
        self.overlay = Some(Overlay::Pause(Pause::default()));
        if let Some(session) = self.session.as_mut() {
            session.hold();
        }
    }
    /// Closes every overlay, the final scores waiting their turn too.
    pub(super) fn clear_overlays(&mut self) {
        self.overlay = None;
        self.match_over_next = None;
    }
    pub(super) fn return_to_main_menu(&mut self) {
        self.session = None;
        self.clear_overlays();
        self.screen = Screen::MainMenu;
        self.menu = Menu::Main(MainMenu::default());
        self.table.reset();
        self.status = t!("status-main-menu").into();
    }
    /// True while a match is running with progress not yet in a save file.
    pub(super) fn has_unsaved_match(&self) -> bool {
        self.session
            .as_ref()
            .is_some_and(Match::has_unsaved_progress)
    }
    /// Leave the match (main menu or quit). With unsaved progress the first
    /// press only warns; pressing the same key again confirms.
    pub(super) fn leave_match(&mut self, leave: Leave) {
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
            self.status = t!("status-unsaved", key = key);
            return;
        }
        match leave {
            Leave::MainMenu => self.return_to_main_menu(),
            Leave::Quit => self.quit = true,
        }
    }
    pub(super) fn default_export_path(&self) -> PathBuf {
        let library = self.library();
        self.session
            .as_ref()
            .map(|session| session.default_save_path(&library))
            .unwrap_or_else(|| library.path_for("match-0"))
    }
    /// Hands `key` to the open overlay and acts on what it asks for.
    pub(super) fn handle_overlay(&mut self, key: KeyEvent) -> Result<(), AppError> {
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
                    self.overlay = self.match_over_next.take().map(Overlay::MatchOver);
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
    pub(super) fn save_match(&mut self, outcome: path_prompt::Outcome, pause: Pause) {
        let path = match outcome {
            path_prompt::Outcome::Stay => return,
            path_prompt::Outcome::Cancel => {
                self.overlay = Some(Overlay::Pause(pause));
                return;
            }
            path_prompt::Outcome::Confirm(path) => path,
        };
        if path.is_empty() {
            self.status = t!("status-enter-save-path").into();
            return;
        }
        let home = self.settings.locations.home.as_deref();
        let path = recordings::with_extension(crate::paths::resolve_user_path(&path, home));
        let Some(session) = self.session.as_mut() else {
            self.overlay = Some(Overlay::Pause(pause));
            self.status = t!("status-no-match").into();
            return;
        };
        match session.save(&path, &unix_timestamp_string()) {
            Ok(()) => {
                self.status = t!("status-saved", path = path.display().to_string());
                self.overlay = Some(Overlay::Pause(pause));
            }
            Err(err) => self.status = t!("status-save-failed", error = err.to_string()),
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
    pub(super) fn finalize_finished_match(&mut self) {
        let library = self.library();
        let earlier = self.finish_replay_write();
        self.report_error(earlier);
        self.replay_write = self
            .session
            .as_mut()
            .and_then(|session| session.write_replay(&library, &unix_timestamp_string()));
    }
    /// Waits for the last match's replay to be written, if it still is.
    ///
    /// # Errors
    ///
    /// The write's.
    pub(super) fn finish_replay_write(&mut self) -> Result<(), AppError> {
        match self.replay_write.take().map(JoinHandle::join) {
            // A writer that panicked said so on its own.
            None | Some(Err(_)) => Ok(()),
            Some(Ok(written)) => Ok(written?),
        }
    }
    /// Reports how writing the replay went, once it is done.
    pub(super) fn tick_replay_write(&mut self) -> Result<(), AppError> {
        if self
            .replay_write
            .as_ref()
            .is_some_and(JoinHandle::is_finished)
        {
            return self.finish_replay_write();
        }
        Ok(())
    }
    pub(super) fn confirm_load_game(&mut self, load: ResumeSetup) -> Result<(), AppError> {
        let human = load.selected_seat;
        let saved_human_seat = load.saved_human_seat;
        let using_saved = load.using_saved_seat();
        let names = SeatNames::new(load.recording.dealer, human);
        let status = if using_saved {
            t!("status-loaded", seat = names.wind(human))
        } else {
            t!(
                "status-loaded-other-seat",
                seat = names.wind(human),
                saved = names.wind(saved_human_seat)
            )
        };
        if load.recording.game_status != GameStatus::InProgress {
            self.status = t!("status-only-in-progress").into();
            return Ok(());
        }
        if load.recording.game_phase == GamePhase::Ended {
            self.status = t!("status-save-finished").into();
            return Ok(());
        }
        self.open_match(Match::resume_save(load)?);
        self.status = status;
        self.settle_loaded_game()
    }
    /// A loaded game may stop where nobody can act: its hand already ended
    /// (scenario fixtures) or the whole match did. Show that result and move
    /// the match on, so the table never waits on nothing.
    pub(super) fn settle_loaded_game(&mut self) -> Result<(), AppError> {
        let names = self.names();
        let Some(session) = self.session.as_mut() else {
            return Ok(());
        };
        if session.game().is_ended() {
            let over = MatchOver::new(*session.game().scores(), names);
            self.overlay = Some(Overlay::MatchOver(over));
            return Ok(());
        }
        let Some((reason, events)) = session.settle()? else {
            return Ok(());
        };
        self.on_game_events(&events);
        let summary = text::summary_from_end_reason(&reason, names);
        self.overlay = Some(Overlay::HandResult(HandResult::new(summary)));
        Ok(())
    }
    pub(super) fn start_match(&mut self, setup: MatchSetup) -> Result<(), AppError> {
        let seed = (self.new_seed)();
        self.open_match(Match::new(&setup, self.settings.rules_config(), seed)?);
        self.status = t!("status-match-started").into();
        Ok(())
    }
    pub(super) fn handle_table(&mut self, key: &KeyEvent) -> Result<(), AppError> {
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
            furiten: session.game().hand().is_furiten(session.human_seat()),
            turn_seat: self.turn_highlight_seat(),
            menu: &menu,
            pending: self.is_human_pending(),
            timer: self.human_decision_timer_label(),
            aka_dora: session.game().config().aka_dora,
            message: &self.status,
        };
        self.table
            .draw(&data, &self.settings.keybinds, theme, frame);
    }
    /// The seats' names in the hand the last event belongs to.
    pub(super) fn names(&self) -> SeatNames {
        let shown = self.session.as_ref().map_or(0, Match::human_seat);
        SeatNames::new(self.dealer, shown)
    }
    /// Takes `session` as the match in play.
    pub(super) fn open_match(&mut self, session: Match) {
        self.dealer = session.game().dealer();
        self.session = Some(session);
        self.table.reset();
        self.clear_overlays();
        self.screen = Screen::Table;
    }
    pub(super) fn on_game_events(&mut self, events: &[GameEvent]) {
        let names = self.names();
        if let Some(summary) = text::summary_from_events(events, names) {
            self.overlay = Some(Overlay::HandResult(HandResult::new(summary)));
        }
        if let Some(GameEvent::GameEnded { scores }) = events
            .iter()
            .find(|e| matches!(e, GameEvent::GameEnded { .. }))
        {
            if matches!(self.overlay, Some(Overlay::HandResult(_))) {
                self.match_over_next = Some(MatchOver::new(*scores, names));
            } else {
                self.overlay = Some(Overlay::MatchOver(MatchOver::new(*scores, names)));
            }
            self.finalize_finished_match();
        }
        for event in events {
            self.status = describe_event(event, self.names());
            if let GameEvent::HandStarted { dealer, .. } | GameEvent::Dealt { dealer } = event {
                self.dealer = *dealer;
            }
        }
    }
    pub(super) fn is_human_turn(&self) -> bool {
        self.session.as_ref().is_some_and(Match::is_human_turn)
    }
    pub(super) fn current_action_menu(&self) -> ActionMenu {
        self.session
            .as_ref()
            .map(Match::action_menu)
            .unwrap_or_default()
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
