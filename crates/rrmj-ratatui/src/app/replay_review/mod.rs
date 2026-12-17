use rrmj_app::text::describe_event;
use rrmj_app::{Playback, RecordingEntry};

#[cfg(test)]
mod tests;

/// The replay screen's state: the recording being watched, the seat shown, the log's
/// scroll.
pub struct ReplayReview {
    pub entry: RecordingEntry,
    pub playback: Playback,
    /// Seat whose concealed hand is shown (full information).
    pub view_seat: usize,
    pub event_scroll: usize,
}

impl ReplayReview {
    pub fn new(entry: RecordingEntry, playback: Playback) -> Self {
        let view_seat = playback.player().recording().human_seat.unwrap_or(0) % 4;
        Self {
            entry,
            playback,
            view_seat,
            event_scroll: 0,
        }
    }

    pub fn title(&self) -> String {
        self.playback
            .player()
            .recording()
            .meta
            .title
            .clone()
            .unwrap_or_else(|| self.entry.label.clone())
    }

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

    /// Index into [`event_lines`](Self::event_lines) for the playback cursor.
    pub fn cursor_line_index(&self) -> usize {
        self.playback
            .player()
            .event_index()
            .map_or(0, |index| index + 1)
    }

    pub fn scroll_events(&mut self, delta: isize, visible: usize) {
        let len = self.event_lines().len();
        let max = len.saturating_sub(visible.max(1));
        let next = self.event_scroll as isize + delta;
        self.event_scroll = next.clamp(0, max as isize) as usize;
    }

    pub fn sync_event_scroll_to_cursor(&mut self, visible: usize) {
        let cursor = self.cursor_line_index();
        if cursor < self.event_scroll {
            self.event_scroll = cursor;
        } else if cursor >= self.event_scroll + visible.max(1) {
            self.event_scroll = cursor.saturating_sub(visible.saturating_sub(1));
        }
    }

    pub fn cycle_view_seat(&mut self) {
        self.view_seat = (self.view_seat + 1) % 4;
    }

    pub fn set_view_seat(&mut self, seat: usize) {
        self.view_seat = seat % 4;
    }

    /// The status line: the event at the cursor, or the match's start.
    pub fn status(&self) -> String {
        self.playback
            .current_event()
            .map_or_else(|| "Match start".into(), describe_event)
    }
}
