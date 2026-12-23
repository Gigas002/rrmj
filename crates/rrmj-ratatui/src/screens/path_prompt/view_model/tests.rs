use std::path::PathBuf;

use super::*;

#[test]
fn each_purpose_has_its_wording_and_the_path_is_the_input() {
    let keys = Keybinds::default_map();
    let save = build(
        &PathPrompt::new(Purpose::Save, &PathBuf::from("/s/a")),
        &keys,
    );
    assert_eq!(save.dialog.title, "Save game");
    assert_eq!(
        save.dialog.lines[2],
        FormLine::Input(TextInput::new("/s/a"))
    );
    assert_eq!(save.dialog.hints[0].label, "save");
    let import = build(&PathPrompt::new(Purpose::Import, &PathBuf::new()), &keys);
    assert_eq!(import.dialog.title, "Import scenario");
    assert_eq!(import.dialog.hints[0].label, "import");
}
