use super::*;

fn keys_of(hints: &[Hint]) -> Vec<(&str, &str)> {
    hints
        .iter()
        .map(|h| (h.key.as_str(), h.label.as_str()))
        .collect()
}

#[test]
fn menus_lists_and_forms_name_the_default_keys() {
    let keys = Keybinds::default_map();
    assert_eq!(
        keys_of(&menu(&keys)),
        [
            ("Up/Down", "navigate"),
            ("Enter", "select"),
            ("h", "help"),
            ("?", "rules")
        ]
    );
    assert_eq!(keys_of(&list(&keys))[2], ("Esc", "back"));
    assert_eq!(
        keys_of(&form(&keys, "start")),
        [
            ("Up/Down", "navigate"),
            ("Space/Tab", "change"),
            ("Enter", "start"),
            ("Esc", "back")
        ]
    );
}
