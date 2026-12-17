use super::*;
use crate::widgets::menu_frame::MenuLine;

#[test]
fn each_kind_has_its_title_and_empty_message() {
    let keys = Keybinds::default_map();
    let saves = build(&Recordings::new(Kind::Saves, Vec::new()), &keys);
    assert_eq!(saves.frame.title, "Load game");
    assert_eq!(
        saves.frame.lines[0],
        MenuLine::Text("No in-progress saves.".into())
    );
    let replays = build(&Recordings::new(Kind::Replays, Vec::new()), &keys);
    assert_eq!(replays.frame.title, "Replays");
    assert_eq!(
        replays.frame.lines[0],
        MenuLine::Text("No finished replays.".into())
    );
    let hint_keys: Vec<&str> = saves.frame.hints.iter().map(|h| h.key.as_str()).collect();
    assert_eq!(hint_keys, ["Up/Down", "Enter", "Esc", "h", "?"]);
}
