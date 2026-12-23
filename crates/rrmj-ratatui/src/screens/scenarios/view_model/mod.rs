//! A list of scenarios as plain values, read from its state; drawn by [`super::view`].

use super::{Scenarios, Source};
use crate::ui::input::{BindAction, Keybinds};
use crate::widgets::key_hints;
use crate::widgets::menu_frame::{self, MenuLine};
use crate::widgets::scenario_list;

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
            "Scenarios",
            vec![
                MenuLine::Text("No scenarios found.".into()),
                MenuLine::Hint(format!("Directory: {}", dir.display())),
                MenuLine::Hint("Set scenarios_dir in config.toml or copy JSON packs there.".into()),
            ],
        ),
        #[cfg(feature = "debug-menu")]
        Source::Debug => (
            "Debug scenarios",
            vec![
                MenuLine::Text("No scenarios found.".into()),
                MenuLine::Hint("Repo fixtures: examples/scenarios (debug build only)".into()),
            ],
        ),
    };
    let filter = format!("filter: {}", list.filter().unwrap_or("all"));
    let mut hints = key_hints::list(keys);
    let own = [
        key_hints::hint(keys, BindAction::FilterScenarios, &filter),
        key_hints::hint(keys, BindAction::ImportScenario, "import"),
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
