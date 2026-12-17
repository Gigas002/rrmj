//! The cheatsheet as plain values: its lines from the scroll on; drawn by
//! [`super::view`].

use super::Rules;
use super::content::{self, CheatLine};

#[cfg(test)]
mod tests;

/// What the cheatsheet shows.
#[derive(Debug, Clone)]
pub struct RulesVm {
    /// Every line of the cheatsheet.
    pub lines: Vec<CheatLine>,
    /// The first line shown.
    pub scroll: usize,
}

/// The cheatsheet's view of `rules`.
pub fn build(rules: &Rules) -> RulesVm {
    RulesVm {
        lines: content::all_cheat_lines(),
        scroll: rules.scroll(),
    }
}
