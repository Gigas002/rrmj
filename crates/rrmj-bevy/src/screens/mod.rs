//! Top-level Bevy screen states and shared match handoff resource.

pub mod menu;
pub mod table;

use bevy::prelude::*;
use rrmj_app::Match;

/// Which top-level screen is active.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, States)]
pub enum AppScreen {
    /// Main menu and its setup/saves/settings dialogs.
    #[default]
    Menu,
    /// Playable riichi mahjong table.
    Table,
}

/// Active match shared between the menu handoff and the playable table screen.
#[derive(Resource, Default)]
pub struct ActiveMatch {
    /// The match currently in play, if any.
    pub session: Option<Match>,
    /// Status banner message handed off on start/load.
    pub initial_message: String,
}

/// Replaces Unicode punctuation absent from Bevy's built-in default font so UI labels
/// never render missing-glyph tofu boxes.
pub(crate) fn clean_glyphs(text: &str) -> String {
    text.replace('·', "|")
        .replace('—', "-")
        .replace('…', "...")
        .replace('×', "x")
        .replace('→', "->")
}
