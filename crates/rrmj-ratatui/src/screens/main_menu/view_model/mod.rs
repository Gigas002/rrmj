//! The main menu as plain values, read from its state; drawn by [`super::view`].

use super::MainMenu;
use crate::ui::input::Keybinds;
use crate::widgets::key_hints;
use crate::widgets::menu_frame::{self, MenuLine};
use rrmj_i18n::t;

#[cfg(test)]
mod tests;

/// What the main menu shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MainMenuVm {
    /// The frame: title, entries, hints.
    pub frame: menu_frame::Props,
}

/// The main menu's view of `menu`, its hints naming `keys`' keys.
pub fn build(menu: &MainMenu, keys: &Keybinds) -> MainMenuVm {
    let selected = menu.selected();
    MainMenuVm {
        frame: menu_frame::Props {
            title: t!("menu-title").into(),
            lines: menu
                .items()
                .iter()
                .map(|item| MenuLine::Item {
                    label: item.label().into(),
                    detail: None,
                    selected: *item == selected,
                })
                .collect(),
            hints: key_hints::menu(keys),
        },
    }
}
