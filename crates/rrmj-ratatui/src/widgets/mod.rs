//! Widgets: pieces of a screen that know the game, built from `rrmj-ratatui-ui`'s atoms
//! and molecules. Each has `Props` (plain values), a pure `props(...)` from the game's
//! values, and `render`.
//!
//! - [`menu_frame`]: the title art, a titled box of menu lines, the hints.
//! - [`recording_list`]: saves or replays as menu lines.
//! - [`scenario_list`]: scenario packs as menu lines.

pub mod menu_frame;
pub mod recording_list;
pub mod scenario_list;
