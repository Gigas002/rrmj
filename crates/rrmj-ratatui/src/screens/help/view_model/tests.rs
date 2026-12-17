use super::*;

#[test]
fn every_binding_then_the_screen_under_it() {
    let keys = Keybinds::default_map();
    let menu = build(&Help::new(Context::Menu), &keys);
    assert_eq!(
        menu.lines[0],
        HelpLine::Text("Keybind help — press h or Esc to close".into())
    );
    assert_eq!(menu.lines.len(), 2 + keys.entries().len());

    let table = build(&Help::new(Context::Table), &keys);
    assert!(
        table
            .lines
            .contains(&HelpLine::Heading("At the table".into()))
    );
    let replay = build(&Help::new(Context::Replay), &keys);
    assert!(
        replay
            .lines
            .contains(&HelpLine::Heading("Replay (observe only)".into()))
    );
    assert!(
        !replay
            .lines
            .contains(&HelpLine::Heading("At the table".into()))
    );
}
