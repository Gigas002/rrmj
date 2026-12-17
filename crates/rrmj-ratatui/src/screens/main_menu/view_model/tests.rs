use super::*;
use crate::screens::main_menu::Item;

#[test]
fn every_entry_and_the_cursor() {
    let vm = build(&MainMenu::at(Item::Scenarios), &Keybinds::default_map());
    assert_eq!(vm.frame.title, "Main menu");
    let labels: Vec<(&str, bool)> = vm
        .frame
        .lines
        .iter()
        .map(|line| match line {
            MenuLine::Item {
                label, selected, ..
            } => (label.as_str(), *selected),
            other => panic!("not an entry: {other:?}"),
        })
        .collect();
    assert_eq!(labels.len(), Item::all().len());
    assert_eq!(labels[0], ("Start game", false));
    assert_eq!(labels[3], ("Scenarios", true));
    assert_eq!(labels.last(), Some(&("Exit", false)));
}
