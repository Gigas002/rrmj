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
