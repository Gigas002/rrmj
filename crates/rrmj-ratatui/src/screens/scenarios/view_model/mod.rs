//! A list of scenarios as plain values, read from its state; drawn by [`super::view`].

use super::{Scenarios, Source};
use crate::ui::input::{BindAction, Keybinds};
use crate::widgets::key_hints;
use crate::widgets::menu_frame::{self, MenuLine};
use crate::widgets::scenario_list;
use rrmj_i18n::t;

#[cfg(test)]
mod tests;

/// What the list shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenariosVm {
    /// The frame: title, scenarios, hints.
    pub frame: menu_frame::Props,
}

/// The list's view of `list`, its hints naming `keys`' keys.
pub fn build(list: &Scenarios, keys: &Keybinds) -> ScenariosVm {
    let (title, empty) = match list.source() {
        Source::Player(dir) => (
            t!("scenarios-title"),
            vec![
                MenuLine::Text(t!("scenarios-none").into()),
                MenuLine::Hint(t!("scenarios-directory", path = dir.display().to_string())),
                MenuLine::Hint(t!("scenarios-where").into()),
            ],
        ),
        #[cfg(feature = "debug-menu")]
        Source::Debug => (
            t!("debug-title"),
            vec![
                MenuLine::Text(t!("scenarios-none").into()),
                MenuLine::Hint(t!("debug-where").into()),
            ],
        ),
    };
    let filter = t!(
        "hint-filter",
        tag = list.filter().unwrap_or(t!("filter-all"))
    );
    let mut hints = key_hints::list(keys);
    let own = [
        key_hints::hint(keys, BindAction::FilterScenarios, &filter),
        key_hints::hint(keys, BindAction::ImportScenario, t!("hint-import")),
    ];
    hints.splice(3..3, own);
    ScenariosVm {
        frame: menu_frame::Props {
            title: title.into(),
            lines: scenario_list::props(&list.shown(), list.selected(), empty),
            hints,
        },
    }
}
