//! The replay as plain values, read from its state; drawn by [`super::view`].

use rrmj_app::text::hand_label;
use rrmj_core::agent::PlayerView;
use rrmj_i18n::t;

use super::Replay;
use crate::ui::input::{BindAction, Keybinds, format_chord};
use crate::widgets::center_panel::phase_label;
use crate::widgets::playfield::{self, Board};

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
        furiten: game.hand().is_furiten(replay.view_seat()),
        aka_dora: recording.rules_config.aka_dora,
    };
    let names = replay.names();
    let key = |action| format_chord(keys.chord(action));
    let status = t!(
        "replay-status",
        position = playback.position_label(),
        seat = names.name(replay.view_seat()),
        phase = phase_label(game.hand().phase()),
        title = replay.title(),
        play = key(BindAction::PlayPause),
        previous = key(BindAction::TilePrev),
        next = key(BindAction::TileNext),
        view = key(BindAction::MenuCycle),
        back = key(BindAction::Back),
    );

    let mut info = vec![
        InfoLine::Title(replay.title()),
        InfoLine::Blank,
        InfoLine::Text(t!("replay-seed", seed = recording.seed.to_string())),
        InfoLine::Text(t!("replay-hands", count = recording.hand_index)),
        InfoLine::Text(t!(
            "replay-saved-at",
            hand = hand_label(recording.round_wind, recording.kyoku),
            honba = recording.honba
        )),
        InfoLine::Blank,
        InfoLine::Text(t!("replay-scores").into()),
    ];
    info.extend(game.scores().iter().enumerate().map(|(seat, &score)| {
        let line = t!("replay-score", seat = names.name(seat), score = score);
        InfoLine::Text(format!("  {line}"))
    }));
    info.extend([
        InfoLine::Blank,
        InfoLine::Text(t!("replay-playback").into()),
        InfoLine::Text(format!(
            "  {}",
            t!(
                "replay-start-end",
                start = key(BindAction::ReplayStart),
                end = key(BindAction::ReplayEnd)
            )
        )),
        InfoLine::Text(format!(
            "  {}",
            t!(
                "replay-hand-keys",
                next = key(BindAction::NextHand),
                previous = key(BindAction::PreviousHand)
            )
        )),
        InfoLine::Text(format!(
            "  {}",
            t!(
                "replay-view-keys",
                keys = [0, 1, 2, 3]
                    .map(|seat| key(BindAction::ViewSeat(seat)))
                    .join("/")
            )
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
        log_title: t!(
            "replay-log",
            up = key(BindAction::ScrollUp),
            down = key(BindAction::ScrollDown),
            total = log.len()
        ),
        log,
        cursor,
        scroll: replay.scroll(),
    }
}
