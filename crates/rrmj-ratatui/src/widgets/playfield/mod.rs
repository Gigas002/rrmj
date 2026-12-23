//! The table seen from one seat: that seat at the bottom, the others right, across and
//! left, the round and the wall in the middle. The match and the replay both draw it.
//!
//! ```text
//! ┌──────────── North (Across) ────────────┐
//! └────────────────────────────────────────┘
//! ┌ West (Left) ┐┌ Table ────────┐┌ South (Right) ┐
//! └─────────────┘└───────────────┘└───────────────┘
//! ┌────────────── East (You) ──────────────┐
//! │ 1m 2m 3m ...                           │
//! └────────────────────────────────────────┘
//! ```

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use rrmj_app::text::SeatNames;
use rrmj_core::agent::PlayerView;
use rrmj_core::tile::Tile;
use rrmj_ratatui_ui::tokens::theme::Theme;

use crate::widgets::center_panel;
use crate::widgets::seat_panel::{self, Hand};
use crate::widgets::tiles::{self, Marks};

#[cfg(test)]
mod tests;

/// The game's values the playfield is built from.
#[derive(Debug, Clone, Copy)]
pub struct Board<'a> {
    /// What the seat shown sees.
    pub view: &'a PlayerView,
    /// Tiles left in the live wall.
    pub live_remaining: usize,
    /// Whose turn it is (the discarder's while others may call).
    pub turn_seat: Option<usize>,
    /// The hand tile under the cursor, by index in [`sorted_hand`].
    pub selected: Option<usize>,
    /// The latest discard to mark: `(seat, index in its river)`.
    pub recent_discard: Option<(usize, usize)>,
    /// Whether the seat shown can't ron.
    pub furiten: bool,
    /// Whether red fives are dora.
    pub aka_dora: bool,
}

/// What the playfield shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// The seats from the one shown: you, right, across, left.
    pub seats: [seat_panel::Props; 4],
    /// The middle.
    pub center: center_panel::Props,
}

/// The seat shown's concealed tiles, sorted: the order its hand is drawn in.
pub fn sorted_hand(view: &PlayerView) -> Vec<Tile> {
    let mut hand = view.own_concealed.clone();
    hand.sort();
    hand
}

/// The index of `drawn` in `hand`: its last copy, where a drawn tile sorts in.
pub fn drawn_index(hand: &[Tile], drawn: Option<Tile>) -> Option<usize> {
    let drawn = drawn?;
    hand.iter().rposition(|t| *t == drawn)
}

/// Another seat's latest discard while it is still in its river: `(seat, index)`.
pub fn recent_opponent_discard(view: &PlayerView) -> Option<(usize, usize)> {
    let call = view.turn.latest_discard?;
    if call.discarder == view.seat {
        return None;
    }
    let river = &view.seats[call.discarder].discards;
    let index = river.iter().rposition(|tile| *tile == call.tile)?;
    Some((call.discarder, index))
}

/// The playfield of `board`.
pub fn props(board: &Board<'_>) -> Props {
    let view = board.view;
    let shown = view.seat;
    let names = SeatNames::new(view.dealer, shown);
    let hand = sorted_hand(view);
    let drawn = drawn_index(&hand, view.turn.drawn_tile());
    let focus = board.selected.or(drawn).and_then(|i| hand.get(i).copied());
    let seat = |rel: usize, align: Alignment| {
        let seat = (shown + rel) % 4;
        let seat_view = &view.seats[seat];
        let river = Marks {
            matching: focus,
            recent: board
                .recent_discard
                .filter(|(s, _)| *s == seat)
                .map(|(_, i)| i),
            dora_indicators: &view.dora_indicators,
            aka_dora: board.aka_dora,
            ..Marks::default()
        };
        let hand = if rel == 0 {
            Hand::Own(tiles::row(
                &hand,
                &Marks {
                    selected: board.selected,
                    drawn,
                    dora_indicators: &view.dora_indicators,
                    aka_dora: board.aka_dora,
                    ..Marks::default()
                },
            ))
        } else {
            Hand::Hidden(seat_view.concealed_count)
        };
        seat_panel::Props {
            name: names.name(seat),
            dealer: seat == view.dealer,
            score: view.scores[seat],
            riichi: seat_view.riichi,
            furiten: rel == 0 && board.furiten,
            active: board.turn_seat == Some(seat),
            melds: seat_view
                .melds
                .iter()
                .map(|meld| tiles::meld(meld, &view.dora_indicators, board.aka_dora))
                .collect(),
            river: tiles::row(&seat_view.discards, &river),
            hand,
            align,
        }
    };
    Props {
        seats: [
            seat(0, Alignment::Center),
            seat(1, Alignment::Right),
            seat(2, Alignment::Center),
            seat(3, Alignment::Left),
        ],
        center: center_panel::props(view, board.live_remaining),
    }
}

/// The least a panel is drawn in: a frame and a row.
const LEAST: u16 = 3;

/// The heights of the across seat, the middle and the own panel, in `height` rows. The own
/// panel comes first, with a row each for the river, the melds and the hand; then the
/// middle; the seat across takes what they leave.
fn heights(height: u16) -> [u16; 3] {
    let share = |percent: u16| height.saturating_mul(percent) / 100;
    let own = share(35).max(5).min(height);
    let rest = height - own;
    let across = share(28).max(LEAST).min(rest.saturating_sub(5));
    let across = if across < LEAST { 0 } else { across };
    let middle = rest - across;
    if middle < LEAST {
        return [0, 0, height];
    }
    [across, middle, own]
}

/// Draws the playfield over `area`.
pub fn render(props: &Props, theme: &Theme, frame: &mut Frame, area: Rect) {
    let [across, middle, you] =
        Layout::vertical(heights(area.height).map(Constraint::Length)).areas(area);
    let [left, center, right] = Layout::horizontal([
        Constraint::Percentage(30),
        Constraint::Percentage(40),
        Constraint::Percentage(30),
    ])
    .areas(middle);
    let [own, right_seat, across_seat, left_seat] = &props.seats;
    if across.height > 0 {
        seat_panel::render(across_seat, theme, frame, across);
    }
    if middle.height > 0 {
        seat_panel::render(left_seat, theme, frame, left);
        center_panel::render(&props.center, theme, frame, center);
        seat_panel::render(right_seat, theme, frame, right);
    }
    seat_panel::render(own, theme, frame, you);
}
