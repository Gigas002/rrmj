//! Widgets: pieces of a screen that know the game, built from `rrmj-ratatui-ui`'s atoms
//! and molecules. Each has `Props` (plain values), a pure `props(...)` from the game's
//! values, and `render` (or `line`, for a widget that is one line of another).
//!
//! - [`key_hints`]: the hints under a screen, naming the bound keys.
//! - [`menu_frame`]: the title art, a titled box of menu lines, the hints.
//! - [`recording_list`]: saves or replays as menu lines.
//! - [`scenario_list`]: scenario packs as menu lines.
//! - [`form_dialog`]: a form in a dialog: text, fields, seats, the confirm entry, hints.
//! - [`seat_row`]: a seat of the new-game form, its player and difficulty.
//! - [`tiles`]: the game's tiles as the design system's faces, with their roles.
//! - [`seat_panel`]: one seat at the table: score, melds, river, hand.
//! - [`center_panel`]: the round, the wall, the dora, the riichi sticks.
//! - [`playfield`]: the four seats and the middle, seen from one seat.
//! - [`action_bar`]: what the human may do now, with its keys.

pub mod action_bar;
pub mod center_panel;
pub mod form_dialog;
pub mod key_hints;
pub mod menu_frame;
pub mod playfield;
pub mod recording_list;
pub mod scenario_list;
pub mod seat_panel;
pub mod seat_row;
pub mod tiles;
