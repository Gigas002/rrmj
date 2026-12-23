//! A finished match played back: the board at the cursor seen from one seat (with every
//! hand open), the event log, and what the recording says about itself. The playback runs
//! on its own (Space) or a step at a time.
//!
//! This module is its state and what keys do; [`view_model`] reads it into plain values,
//! [`view`] draws them.
//!
//! ```text
//! ┌ Replay ──────────────────────────────────────────────────────┐
//! │                    (the board: playfield)                    │
//! └──────────────────────────────────────────────────────────────┘
//! 12/240 · View East (You) · Discard · Match 3 · Space play/pause · Left/Right step …
//! ┌ Replay info ──────────┐┌ Event log (Up/Down scroll, 241 total) ┐
//! │ Seed, scores, keys    ││  12. South discards 5p                │
//! └───────────────────────┘└───────────────────────────────────────┘
//! ```

use rrmj_i18n::t;
use std::time::Duration;

use ratatui::Frame;
use rrmj_app::text::{SeatNames, describe_event};
use rrmj_app::{Playback, RecordingEntry};
use rrmj_ratatui_ui::tokens::theme::Theme;

use crate::ui::input::{BindAction, Key, Keybinds};

#[cfg(test)]
mod tests;
pub mod view;
pub mod view_model;

/// Log lines a page key scrolls.
const PAGE: usize = 8;

/// What a key did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing the root must act on.
    Stay,
    /// Back to the main menu.
    Back,
    /// Quit.
    Quit,
}

/// The replay's state: the recording being watched, the seat shown, the log's scroll.
pub struct Replay {
    entry: RecordingEntry,
    playback: Playback,
    view_seat: usize,
    /// Who dealt when the recording starts.
    first_dealer: usize,
    /// The log's first line shown once the player scrolled it; it follows the cursor until
    /// then, and again after a step.
    scroll: Option<usize>,
}

impl Replay {
    /// The replay of `playback`, read from `entry`, seen from the recording's human seat.
    pub fn new(entry: RecordingEntry, playback: Playback) -> Self {
        let view_seat = playback.player().recording().human_seat.unwrap_or(0) % 4;
        let first_dealer = playback.player().game().dealer();
        Self {
            entry,
            playback,
            view_seat,
            first_dealer,
            scroll: None,
        }
    }

    /// The playback.
    pub fn playback(&self) -> &Playback {
        &self.playback
    }

    /// The seat the board is seen from.
    pub fn view_seat(&self) -> usize {
        self.view_seat
    }

    /// The first log line shown, if the player scrolled the log away from the cursor.
    pub fn scroll(&self) -> Option<usize> {
        self.scroll
    }

    /// The recording's title, or its file's label.
    pub fn title(&self) -> String {
        self.playback
            .player()
            .recording()
            .meta
            .title
            .clone()
            .unwrap_or_else(|| self.entry.label.clone())
    }

    /// The event log: the match's start, then each event, numbered.
    pub fn event_lines(&self) -> Vec<String> {
        let mut lines = vec![format!("    · {}", t!("replay-match-start"))];
        let mut names = SeatNames::new(self.first_dealer, self.view_seat);
        let events = &self.playback.player().recording().events;
        lines.extend(events.iter().enumerate().map(|(i, event)| {
            let line = format!("{:>4}. {}", i + 1, describe_event(event, names));
            names = names.after(event);
            line
        }));
        lines
    }

    /// The log line of the playback's cursor.
    pub fn cursor_line(&self) -> usize {
        self.playback
            .player()
            .event_index()
            .map_or(0, |index| index + 1)
    }

    /// The event at the cursor, or the match's start.
    pub fn status(&self) -> String {
        self.playback.current_event().map_or_else(
            || t!("replay-at-start").into(),
            |event| describe_event(event, self.names()),
        )
    }

    /// The seats' names at the cursor.
    pub fn names(&self) -> SeatNames {
        SeatNames::new(self.playback.player().game().dealer(), self.view_seat)
    }

    /// Scrolls the log by `lines`, from just above the cursor if it followed it so far.
    fn scroll_by(&mut self, lines: isize) {
        let from = self
            .scroll
            .unwrap_or_else(|| self.cursor_line().saturating_sub(PAGE / 2));
        let last = self.playback.player().event_count();
        self.scroll = Some(from.saturating_add_signed(lines).min(last));
    }

    /// Brings the playback up to `now`; the log follows the cursor.
    ///
    /// # Errors
    ///
    /// A recording whose events the engine refuses.
    pub fn update(&mut self, now: Duration) -> Result<(), rrmj_core::Error> {
        let cursor = self.cursor_line();
        self.playback.tick(now)?;
        if self.cursor_line() != cursor {
            self.scroll = None;
        }
        Ok(())
    }

    /// Handles `key` at `now`: the replay keys play or pause, go to either end or to the
    /// next or previous hand and pick the seat, the tile keys step, the cycle key takes the
    /// next seat, the scroll keys scroll the log, Esc goes back.
    ///
    /// # Errors
    ///
    /// A recording whose events the engine refuses.
    pub fn key(
        &mut self,
        key: Key,
        keys: &Keybinds,
        now: Duration,
    ) -> Result<Outcome, rrmj_core::Error> {
        if keys.pressed(key, BindAction::Back) {
            return Ok(Outcome::Back);
        }
        if keys.pressed(key, BindAction::Quit) {
            return Ok(Outcome::Quit);
        }
        if keys.pressed(key, BindAction::PlayPause) {
            self.playback.toggle(now);
            return Ok(Outcome::Stay);
        }
        if let Some(seat) = (0..4).find(|seat| keys.pressed(key, BindAction::ViewSeat(*seat))) {
            self.view_seat = seat;
            return Ok(Outcome::Stay);
        }
        if keys.pressed(key, BindAction::MenuCycle) {
            self.view_seat = (self.view_seat + 1) % 4;
            return Ok(Outcome::Stay);
        }
        let scrolled = keys.scrolls(key, PAGE);
        if scrolled != 0 {
            self.scroll_by(scrolled);
            return Ok(Outcome::Stay);
        }
        if keys.pressed(key, BindAction::TilePrev) {
            self.playback.step_back()?;
        } else if keys.pressed(key, BindAction::TileNext) {
            self.playback.step_forward()?;
        } else if keys.pressed(key, BindAction::ReplayStart) {
            self.playback.seek_start()?;
        } else if keys.pressed(key, BindAction::ReplayEnd) {
            self.playback.seek_end()?;
        } else if keys.pressed(key, BindAction::NextHand) {
            self.playback.seek_next_hand()?;
        } else if keys.pressed(key, BindAction::PreviousHand) {
            self.playback.seek_prev_hand()?;
        } else {
            return Ok(Outcome::Stay);
        }
        self.scroll = None;
        Ok(Outcome::Stay)
    }

    /// Draws the replay: its view model, built now, through its view.
    pub fn draw(&self, keys: &Keybinds, theme: &Theme, frame: &mut Frame) {
        view::draw(&view_model::build(self, keys), theme, frame);
    }
}
