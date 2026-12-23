use ratatui::crossterm::event::KeyCode;

use super::*;
use crate::app::Overlay;
use crate::app::Screen;
use crate::app::tests::{app_in, press};
use crate::screens::main_menu::Item as MainMenuItem;

fn launch_scenario(dir: &std::path::Path, name: &str) -> App {
    let mut app = app_in(dir);
    app.settings.scenarios_dir = Some(crate::paths::bundled_debug_scenarios_dir());
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    let Menu::Scenarios(list) = &app.menu else {
        panic!("not the scenarios: {:?}", app.menu);
    };
    let index = list
        .shown()
        .iter()
        .position(|entry| entry.path.file_stem().is_some_and(|stem| stem == name))
        .expect("scenario listed");
    for _ in 0..index {
        press(&mut app, KeyCode::Down);
    }
    press(&mut app, KeyCode::Enter);
    assert!(
        matches!(app.dialog, Some(Dialog::Resume(_))),
        "seat picker open"
    );
    press(&mut app, KeyCode::Up);
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.screen, Screen::Table, "{}", app.status);
    app
}

#[test]
fn a_scenario_saved_after_its_hand_ended_moves_on() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = launch_scenario(dir.path(), "four_winds_abortive");
    let Some(Overlay::HandResult(result)) = &app.overlay else {
        panic!("the ended hand is shown");
    };
    assert_eq!(result.summary().title, "Abortive draw");

    press(&mut app, KeyCode::Enter);
    assert!(app.overlay.is_none());
    let game = app.session.as_ref().unwrap().game();
    assert!(
        game.pending_seat().is_some(),
        "the next hand is dealt and someone must act"
    );
}

#[test]
fn a_finished_match_scenario_shows_the_summary() {
    let dir = tempfile::tempdir().unwrap();
    let app = launch_scenario(dir.path(), "match_finished");
    assert!(matches!(app.overlay, Some(Overlay::MatchOver(_))));
}

#[test]
fn keys_in_the_scenario_seat_picker_stay_there() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app_in(dir.path());
    app.settings.scenarios_dir = Some(crate::paths::bundled_debug_scenarios_dir());
    app.choose(MainMenuItem::Scenarios).unwrap();
    press(&mut app, KeyCode::Enter);
    assert!(matches!(app.dialog, Some(Dialog::Resume(_))));
    let menu = app.menu.clone();
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Down);
    assert_eq!(app.menu, menu, "the menu below did not move");
}
