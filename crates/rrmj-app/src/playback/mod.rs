//! A finished recording stepped through: one event at a time, by hand, or playing on its
//! own at the pace given, on the clock the frontend gives.

use rrmj_i18n::t;
use std::time::Duration;

use rrmj_core::event::Event;
use rrmj_core::replay::{GameRecording, RecordingPlayer};

#[cfg(test)]
mod tests;

/// A recording being watched.
pub struct Playback {
    player: RecordingPlayer,
    playing: bool,
    step_delay_ms: u64,
    /// No autoplay step before this time.
    wait_until: Option<Duration>,
}

impl std::fmt::Debug for Playback {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Playback")
            .field("event_index", &self.player.event_index())
            .field("playing", &self.playing)
            .field("step_delay_ms", &self.step_delay_ms)
            .finish_non_exhaustive()
    }
}

impl Playback {
    /// `recording` at its start, paused; autoplay steps every `step_delay_ms`.
    ///
    /// # Errors
    ///
    /// The engine's, when the recording can't be replayed.
    pub fn new(recording: GameRecording, step_delay_ms: u64) -> Result<Self, rrmj_core::Error> {
        Ok(Self {
            player: RecordingPlayer::new(recording)?,
            playing: false,
            step_delay_ms,
            wait_until: None,
        })
    }

    /// The engine's player: the game at the cursor, the recording, the hand boundaries.
    pub fn player(&self) -> &RecordingPlayer {
        &self.player
    }

    /// Whether it plays on its own.
    pub fn is_playing(&self) -> bool {
        self.playing
    }

    /// The event at the cursor; `None` at the start.
    pub fn current_event(&self) -> Option<&Event> {
        self.player
            .event_index()
            .and_then(|index| self.player.recording().events.get(index))
    }

    /// Starts or stops playing; at the end it stays stopped. Playing takes its first step
    /// at the next [`tick`](Self::tick).
    pub fn toggle(&mut self, now: Duration) {
        if self.playing || self.player.at_end() {
            self.stop();
            return;
        }
        self.playing = true;
        self.wait_until = Some(now);
    }

    fn stop(&mut self) {
        self.playing = false;
        self.wait_until = None;
    }

    /// While playing: one step when its time has come, then a wait of the step delay;
    /// stops at the end.
    ///
    /// # Errors
    ///
    /// The engine's, when an event can't be replayed.
    pub fn tick(&mut self, now: Duration) -> Result<(), rrmj_core::Error> {
        if !self.playing || self.player.at_end() {
            self.stop();
            return Ok(());
        }
        if self.wait_until.is_some_and(|until| now < until) {
            return Ok(());
        }
        if !self.player.step_forward()? {
            self.stop();
            return Ok(());
        }
        self.wait_until = Some(now + Duration::from_millis(self.step_delay_ms));
        Ok(())
    }

    /// One event on; stops playing.
    ///
    /// # Errors
    ///
    /// The engine's.
    pub fn step_forward(&mut self) -> Result<(), rrmj_core::Error> {
        self.stop();
        self.player.step_forward().map(|_| ())
    }

    /// One event back; stops playing.
    ///
    /// # Errors
    ///
    /// The engine's.
    pub fn step_back(&mut self) -> Result<(), rrmj_core::Error> {
        self.stop();
        self.player.step_back().map(|_| ())
    }

    /// To the start; stops playing.
    ///
    /// # Errors
    ///
    /// The engine's.
    pub fn seek_start(&mut self) -> Result<(), rrmj_core::Error> {
        self.stop();
        self.player.seek(None)
    }

    /// To the last event; stops playing.
    ///
    /// # Errors
    ///
    /// The engine's.
    pub fn seek_end(&mut self) -> Result<(), rrmj_core::Error> {
        self.stop();
        match self.player.event_count() {
            0 => Ok(()),
            count => self.player.play_to_index(count - 1),
        }
    }

    fn current_hand_index(&self) -> usize {
        let cursor = self.player.event_index().unwrap_or(0);
        self.player
            .hand_boundaries()
            .iter()
            .rposition(|&boundary| boundary <= cursor)
            .unwrap_or(0)
    }

    /// To the next hand's start, if there is one; stops playing.
    ///
    /// # Errors
    ///
    /// The engine's.
    pub fn seek_next_hand(&mut self) -> Result<(), rrmj_core::Error> {
        self.stop();
        let next = self.current_hand_index() + 1;
        if next < self.player.hand_boundaries().len() {
            self.player.seek_hand(next)?;
        }
        Ok(())
    }

    /// To the previous hand's start, or the start from the first hand; stops playing.
    ///
    /// # Errors
    ///
    /// The engine's.
    pub fn seek_prev_hand(&mut self) -> Result<(), rrmj_core::Error> {
        self.stop();
        match self.current_hand_index() {
            0 => self.seek_start(),
            current => self.player.seek_hand(current - 1),
        }
    }

    /// When the cursor is on a discard: the seat and the tile's index in its river.
    pub fn recent_discard(&self) -> Option<(usize, usize)> {
        match self.current_event()? {
            Event::Discarded { seat, .. } => {
                let river = self.player.game().hand().discards(*seat).len();
                river.checked_sub(1).map(|index| (*seat, index))
            }
            _ => None,
        }
    }

    /// Where the cursor is: `Event 12/340 · paused`, `Event start / 340 · playing`.
    pub fn position_label(&self) -> String {
        let total = self.player.event_count();
        let state = if self.playing {
            t!("replay-playing")
        } else {
            t!("replay-paused")
        };
        match self.player.event_index() {
            Some(i) => t!(
                "replay-position",
                event = i + 1,
                total = total,
                state = state
            ),
            None => t!("replay-position-start", total = total, state = state),
        }
    }
}
