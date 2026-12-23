//! The screens: each fills the terminal (or a dialog over it) for one state of the game,
//! composing widgets. Each is three parts: `mod.rs` (state, what keys do), `view_model/`
//! (pure: state to a plain struct) and `view/` (pure: that struct to the frame)
//! (docs/ARCHITECTURE.md §4.1).
//!
//! - [`main_menu`]: where the game starts.
//! - [`recordings`]: the saves, or the replays.
//! - [`scenarios`]: scenario packs, or in debug builds the repository's own.
//! - [`new_game`]: the form before a new match.
//! - [`resume`]: the seat picker before playing on from a save or scenario.
//! - [`settings`]: the preferences.
//! - [`table`]: the match in play.
//! - [`replay`]: a finished match played back.
//! - [`help`]: the keys, over any screen.
//! - [`rules`]: the riichi cheatsheet, over any screen.
//! - [`pause`]: the pause menu over the table.
//! - [`path_prompt`]: a file path typed in a dialog (save a match, import a scenario).
//! - [`scores`]: the standings over the table.
//! - [`recommendations`]: ways the human's hand could win, over the table.
//! - [`hand_result`]: how the hand ended.
//! - [`match_over`]: the match's final scores.

pub mod hand_result;
pub mod help;
pub mod main_menu;
pub mod match_over;
pub mod new_game;
pub mod path_prompt;
pub mod pause;
pub mod recommendations;
pub mod recordings;
pub mod replay;
pub mod resume;
pub mod rules;
pub mod scenarios;
pub mod scores;
pub mod settings;
pub mod table;
