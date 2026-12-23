use super::*;

fn headings(context: Context) -> Vec<String> {
    let vm = build(&Help::new(context), &Keybinds::default_map());
    vm.lines
        .into_iter()
        .filter_map(|line| match line {
            HelpLine::Heading(text) => Some(text),
            _ => None,
        })
        .collect()
}

#[test]
fn every_binding_once_the_screen_under_it_first() {
    let vm = build(&Help::new(Context::Menu), &Keybinds::default_map());
    let texts = vm.lines.iter().filter(|l| matches!(l, HelpLine::Text(_)));
    assert_eq!(texts.count(), BINDINGS.len());
    assert_eq!(vm.lines.len(), line_count());

    assert_eq!(headings(Context::Menu)[0], "Menus");
    assert_eq!(headings(Context::Table)[0], "At the table");
    assert!(headings(Context::Replay)[0].starts_with("Replay"));
    assert_eq!(headings(Context::Scenarios)[0], "Scenario lists");
    assert_eq!(headings(Context::Scenarios).len(), SECTIONS.len());
}
