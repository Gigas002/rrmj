use ratatui::crossterm::event::KeyCode;

use super::*;
use crate::app::Screen;
use crate::app::tests::{app_in, press};
use crate::screens::scenarios::Source;

#[test]
fn a_debug_scenario_launches_from_its_seat_picker() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app_in(dir.path());
    app.open_scenarios(Source::Debug).expect("the list opens");
    let crate::app::Menu::Scenarios(list) = &app.menu else {
        panic!("not the scenarios: {:?}", app.menu);
    };
    let index = list
        .shown()
        .iter()
        .position(|entry| {
            entry
                .path
                .file_stem()
                .is_some_and(|stem| stem == "dealer_tsumo")
        })
        .expect("the fixture is listed");
    for _ in 0..index {
        press(&mut app, KeyCode::Down);
    }
    press(&mut app, KeyCode::Enter);
    assert!(
        matches!(&app.dialog, Some(Dialog::Resume(picker)) if picker.kind() == ResumeKind::Debug),
        "the debug seat picker"
    );
    press(&mut app, KeyCode::Up);
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.screen, Screen::Table, "{}", app.status);
    assert!(app.status.starts_with("Debug: "), "{}", app.status);
}
