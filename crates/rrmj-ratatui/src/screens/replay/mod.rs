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

use std::time::Duration;

use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;
use rrmj_app::text::describe_event;
use rrmj_app::{Playback, RecordingEntry};
use rrmj_ratatui_ui::tokens::theme::Theme;

use crate::ui::input::{BindAction, Key, Keybinds};

#[cfg(test)]
mod tests;
pub mod view;
pub mod view_model;

/// Log lines the cursor is kept within when it moves.
const VISIBLE: usize = 12;

/// Log lines a page key scrolls.
const PAGE: isize = 8;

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
    scroll: usize,
}

impl Replay {
    /// The replay of `playback`, read from `entry`, seen from the recording's human seat.
    pub fn new(entry: RecordingEntry, playback: Playback) -> Self {
        let view_seat = playback.player().recording().human_seat.unwrap_or(0) % 4;
        Self {
            entry,
            playback,
            view_seat,
            scroll: 0,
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

    /// The first log line shown.
    pub fn scroll(&self) -> usize {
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
        let mut lines = vec!["    · match start".into()];
        lines.extend(
            self.playback
                .player()
                .recording()
                .events
                .iter()
                .enumerate()
                .map(|(i, event)| format!("{:>4}. {}", i + 1, describe_event(event))),
        );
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
        self.playback
            .current_event()
            .map_or_else(|| "Match start".into(), describe_event)
    }

    fn scroll_by(&mut self, delta: isize) {
        let max = self.event_lines().len().saturating_sub(VISIBLE);
        self.scroll = self.scroll.saturating_add_signed(delta).min(max);
    }

    fn follow_cursor(&mut self) {
        let cursor = self.cursor_line();
        if cursor < self.scroll {
            self.scroll = cursor;
        } else if cursor >= self.scroll + VISIBLE {
            self.scroll = cursor + 1 - VISIBLE;
        }
    }

    /// Brings the playback up to `now`; the log follows the cursor.
    ///
    /// # Errors
    ///
    /// A recording whose events the engine refuses.
    pub fn update(&mut self, now: Duration) -> Result<(), rrmj_core::Error> {
        self.playback.tick(now)?;
        self.follow_cursor();
        Ok(())
    }

    /// Handles `key` at `now`: Space plays or pauses, the tile keys step, Home and End go
    /// to either end, `n` and `b` to the next or previous hand, the cycle key and `1`-`4`
    /// change the seat, the menu and page keys scroll the log, Esc goes back.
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
        if key.code == KeyCode::Char(' ') {
            self.playback.toggle(now);
            return Ok(Outcome::Stay);
        }
        if let KeyCode::Char(seat @ '1'..='4') = key.code {
            self.view_seat = usize::from(seat as u8 - b'1');
            return Ok(Outcome::Stay);
        }
        if keys.pressed(key, BindAction::TilePrev) {
            self.playback.step_back()?;
        } else if keys.pressed(key, BindAction::TileNext) {
            self.playback.step_forward()?;
        } else if keys.pressed(key, BindAction::MenuCycle) {
            self.view_seat = (self.view_seat + 1) % 4;
        } else if keys.pressed(key, BindAction::MenuUp) {
            self.scroll_by(-1);
        } else if keys.pressed(key, BindAction::MenuDown) {
            self.scroll_by(1);
        } else {
            match key.code {
                KeyCode::Home => self.playback.seek_start()?,
                KeyCode::End => self.playback.seek_end()?,
                KeyCode::Char('n') => self.playback.seek_next_hand()?,
                KeyCode::Char('b') => self.playback.seek_prev_hand()?,
                KeyCode::PageUp => self.scroll_by(-PAGE),
                KeyCode::PageDown => self.scroll_by(PAGE),
                _ => {}
            }
        }
        self.follow_cursor();
        Ok(Outcome::Stay)
    }

    /// Draws the replay: its view model, built now, through its view.
    pub fn draw(&self, keys: &Keybinds, theme: &Theme, frame: &mut Frame) {
        view::draw(&view_model::build(self, keys), theme, frame);
    }
}
