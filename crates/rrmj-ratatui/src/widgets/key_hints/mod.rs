//! The key hints under a screen, naming the keys bound in `keybinds.toml`: `Up/Down
//! navigate  Enter select  Esc back`. Drawn by the [`rrmj_ratatui_ui::molecules::hints`]
//! molecule.

use rrmj_ratatui_ui::atoms::hint::Hint;

use crate::ui::input::{BindAction, Keybinds, format_chord};

#[cfg(test)]
mod tests;

/// The hint for `action`'s key: `Enter select`.
pub fn hint(keys: &Keybinds, action: BindAction, label: &str) -> Hint {
    Hint::new(format_chord(keys.chord(action)), label)
}

/// Two actions' keys for one label: `Space/Tab change`.
pub fn pair(keys: &Keybinds, first: BindAction, second: BindAction, label: &str) -> Hint {
    Hint::new(
        format!(
            "{}/{}",
            format_chord(keys.chord(first)),
            format_chord(keys.chord(second))
        ),
        label,
    )
}

/// The hints every menu has: move, select, help, rules.
pub fn menu(keys: &Keybinds) -> Vec<Hint> {
    vec![
        pair(keys, BindAction::MenuUp, BindAction::MenuDown, "navigate"),
        hint(keys, BindAction::MenuSelect, "select"),
        hint(keys, BindAction::Help, "help"),
        hint(keys, BindAction::RulesReference, "rules"),
    ]
}

/// The hints of a list: a menu's, with the back key.
pub fn list(keys: &Keybinds) -> Vec<Hint> {
    let mut hints = menu(keys);
    hints.insert(2, hint(keys, BindAction::Back, "back"));
    hints
}

/// The hints of a form: move, change the value, `confirm` (`Enter start`), go back.
pub fn form(keys: &Keybinds, confirm: &str) -> Vec<Hint> {
    vec![
        pair(keys, BindAction::MenuUp, BindAction::MenuDown, "navigate"),
        pair(
            keys,
            BindAction::MenuToggle,
            BindAction::MenuCycle,
            "change",
        ),
        hint(keys, BindAction::MenuSelect, confirm),
        hint(keys, BindAction::Back, "back"),
    ]
}
