//! The screens: each fills the terminal (or a dialog over it) for one state of the game,
//! composing widgets. Each is three parts: `mod.rs` (state, what keys do), `view_model/`
//! (pure: state to a plain struct) and `view/` (pure: that struct to the frame)
//! (docs/ARCHITECTURE.md §4.1).
//!
//! - [`main_menu`]: where the game starts.
//! - [`recordings`]: the saves, or the replays.
//! - [`scenarios`]: scenario packs, or in debug builds the repository's own.

pub mod main_menu;
pub mod recordings;
pub mod scenarios;
