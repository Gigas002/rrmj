//! The replay as plain values, read from its state; drawn by [`super::view`].

use rrmj_app::text::seat_name;
use rrmj_core::agent::PlayerView;

use super::Replay;
use crate::ui::input::{BindAction, Keybinds, format_chord};
use crate::widgets::center_panel::phase_label;
use crate::widgets::playfield::{self, Board};
use crate::widgets::seat_panel::seat_label;

#[cfg(test)]
mod tests;

/// A line of the info panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InfoLine {
    /// The recording's title.
    Title(String),
    /// Plain text.
    Text(String),
    /// An empty line.
    Blank,
}

/// A line of the event log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogLine {
    /// The numbered event.
    pub text: String,
    /// Whether the cursor is on it.
    pub current: bool,
}

/// What the replay shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayVm {
    /// The board at the cursor.
    pub playfield: playfield::Props,
    /// Where the cursor is, the seat, the phase, the title and the keys.
    pub status: String,
    /// The recording's facts and the scores at the cursor.
    pub info: Vec<InfoLine>,
    /// The log's title, with its length.
    pub log_title: String,
    /// The log, from its first line.
    pub log: Vec<LogLine>,
    /// The log line of the cursor.
    pub cursor: usize,
    /// The first log line shown; around the cursor for `None`.
    pub scroll: Option<usize>,
}

/// The replay's view of `replay`, naming `keys`' keys.
pub fn build(replay: &Replay, keys: &Keybinds) -> ReplayVm {
    let playback = replay.playback();
    let game = playback.player().game();
    let recording = playback.player().recording();
    let view = PlayerView::from_game(game, replay.view_seat());
    let board = Board {
        view: &view,
        live_remaining: game.hand().wall().live_remaining(),
        turn_seat: Some(game.hand().current_actor()),
        selected: None,
        recent_discard: playback
            .recent_discard()
            .or_else(|| playfield::recent_opponent_discard(&view)),
        aka_dora: recording.rules_config.aka_dora,
    };
    let key = |action| format_chord(keys.chord(action));
    let status = format!(
        "{} · View {} · {} · {} · {} play/pause · {}/{} step · {} seat · {} back",
        playback.position_label(),
        seat_label(replay.view_seat(), replay.view_seat()),
        phase_label(game.hand().phase()),
        replay.title(),
        key(BindAction::PlayPause),
        key(BindAction::TilePrev),
        key(BindAction::TileNext),
        key(BindAction::MenuCycle),
        key(BindAction::Back),
    );

    let mut info = vec![
        InfoLine::Title(replay.title()),
        InfoLine::Blank,
        InfoLine::Text(format!("Seed: {}", recording.seed)),
        InfoLine::Text(format!("Hands in log: {}", recording.hand_index)),
        InfoLine::Text(format!(
            "Round at save: {} · honba {}",
            recording.round_wind.as_str(),
            recording.honba
        )),
        InfoLine::Blank,
        InfoLine::Text("Scores at cursor:".into()),
    ];
    info.extend(
        game.scores()
            .iter()
            .enumerate()
            .map(|(seat, score)| InfoLine::Text(format!("  {}: {score}", seat_name(seat)))),
    );
    info.extend([
        InfoLine::Blank,
        InfoLine::Text("Playback:".into()),
        InfoLine::Text(format!(
            "  {}/{} — start/end",
            key(BindAction::ReplayStart),
            key(BindAction::ReplayEnd)
        )),
        InfoLine::Text(format!(
            "  {}/{} — next/previous hand",
            key(BindAction::NextHand),
            key(BindAction::PreviousHand)
        )),
        InfoLine::Text(format!(
            "  {} — view seat",
            [0, 1, 2, 3]
                .map(|seat| key(BindAction::ViewSeat(seat)))
                .join("/")
        )),
    ]);
    if let Some(description) = recording.meta.description.as_ref()
        && !description.is_empty()
    {
        info.push(InfoLine::Blank);
        info.push(InfoLine::Text(description.clone()));
    }

    let cursor = replay.cursor_line();
    let log: Vec<LogLine> = replay
        .event_lines()
        .into_iter()
        .enumerate()
        .map(|(index, text)| LogLine {
            text,
            current: index == cursor,
        })
        .collect();
    ReplayVm {
        playfield: playfield::props(&board),
        status,
        info,
        log_title: format!(
            "Event log ({}/{} scroll, {} total)",
            key(BindAction::ScrollUp),
            key(BindAction::ScrollDown),
            log.len()
        ),
        log,
        cursor,
        scroll: replay.scroll(),
    }
}
