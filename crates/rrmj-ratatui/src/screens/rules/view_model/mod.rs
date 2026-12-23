//! The cheatsheet as plain values: its lines from the scroll on; drawn by
//! [`super::view`].

use std::rc::Rc;

use rrmj_i18n::t;
use rrmj_ratatui_ui::atoms::hint::Hint;

use super::Rules;
use super::content::CheatLine;
use crate::ui::input::{BindAction, Keybinds};
use crate::widgets::key_hints;

#[cfg(test)]
mod tests;

/// What the cheatsheet shows.
#[derive(Debug, Clone)]
pub struct RulesVm {
    /// Every line of the cheatsheet.
    pub lines: Rc<[CheatLine]>,
    /// The first line shown.
    pub scroll: usize,
    /// How to scroll and close it.
    pub hints: Vec<Hint>,
}

/// The cheatsheet's view of `rules`, its hints naming `keys`' keys.
pub fn build(rules: &Rules, keys: &Keybinds) -> RulesVm {
    RulesVm {
        lines: Rc::clone(rules.lines()),
        scroll: rules.scroll(),
        hints: vec![
            key_hints::pair(
                keys,
                BindAction::ScrollUp,
                BindAction::ScrollDown,
                t!("hint-scroll"),
            ),
            key_hints::pair(
                keys,
                BindAction::PageUp,
                BindAction::PageDown,
                t!("hint-page"),
            ),
            key_hints::pair(
                keys,
                BindAction::RulesReference,
                BindAction::Back,
                t!("hint-close"),
            ),
        ],
    }
}
