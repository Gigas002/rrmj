use std::path::PathBuf;

use super::*;

#[test]
fn no_scenarios_names_the_directory() {
    let list = Scenarios::new(Source::Player(PathBuf::from("/packs")), Vec::new());
    let vm = build(&list, &Keybinds::default_map());
    assert_eq!(vm.frame.title, "Scenarios");
    assert_eq!(
        vm.frame.lines[1],
        MenuLine::Hint("Directory: /packs".into())
    );
}

#[test]
fn the_hints_name_the_filter_and_the_bound_keys() {
    let text = "[scenarios]\nfilter = \"g\"";
    let keys = Keybinds::parse(text, "keybinds.toml".as_ref()).unwrap();
    let list = Scenarios::new(Source::Player(PathBuf::from("/packs")), Vec::new());
    let hints = build(&list, &keys).frame.hints;
    let shown: Vec<String> = hints
        .iter()
        .map(|hint| format!("{} {}", hint.key, hint.label))
        .collect();
    assert_eq!(shown[3..5], ["g filter: all", "i import"]);
}
