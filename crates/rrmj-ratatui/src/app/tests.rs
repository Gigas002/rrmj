use std::path::PathBuf;

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use rrmj_core::ai::Difficulty;

use super::*;

pub(super) fn press(app: &mut App, code: KeyCode) {
    app.handle_key(KeyEvent::new(code, KeyModifiers::NONE))
        .expect("key handled");
}

pub(super) fn app_in(dir: &std::path::Path) -> App {
    let settings = Settings {
        recordings_dir: Some(dir.join("recordings")),
        scenarios_dir: Some(dir.join("scenarios")),
        ..Settings::default()
    };
    let mut app = App::new(settings, &crate::testing::cheatsheet());
    app.new_seed = || 7;
    app
}

/// A match with the human in seat 0 and three CPUs, nothing played yet.
pub(super) fn app_with_match(dir: &std::path::Path) -> App {
    let mut app = app_in(dir);
    let form = NewGame::new(Difficulty::Easy, 0, rrmj_app::Timers::new(0, 0, 0));
    app.start_match(form.into_setup()).expect("match starts");
    app
}

#[test]
fn a_match_is_dealt_from_the_seed_it_is_given() {
    let dir = tempfile::tempdir().unwrap();
    let app = app_with_match(dir.path());
    assert_eq!(app.session.unwrap().game().seed(), 7);
}

#[test]
fn errors_are_reported_not_fatal() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app_in(dir.path());
    app.report_error(Err(AppError::Config {
        path: PathBuf::from("x"),
        detail: "boom".into(),
    }));
    assert!(app.status.starts_with("Error:"), "{}", app.status);
    assert!(!app.quit);
}

#[test]
fn the_app_runs_in_the_loop_on_scripted_keys_and_a_manual_clock() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use rrmj_app::ManualClock;

    use crate::testing::{Scripted, Step};

    let dir = tempfile::tempdir().unwrap();
    let mut app = app_in(dir.path());
    let clock = ManualClock::new();
    let key = |code| Step::Key(Key::new(code, KeyModifiers::NONE));
    let script = [
        Step::Wait,
        key(KeyCode::Char('h')),
        Step::Wait,
        key(KeyCode::Esc),
        key(KeyCode::Char('q')),
    ];
    let mut events = Scripted::new(&clock, script);
    let mut terminal = Terminal::new(TestBackend::new(100, 32)).unwrap();
    let mut draws = 0;
    ui::run(&mut app, &mut events, &clock, &mut |app: &App| {
        draws += 1;
        let Ok(_) = terminal.draw(|frame| app.draw(frame));
        Ok(())
    })
    .unwrap();
    assert!(app.quit);
    assert_eq!(app.now, ui::FRAME * 2, "time came from the clock");
    assert_eq!(draws, 5);
}

#[test]
fn ctrl_c_stops_the_game_even_in_a_match() {
    use rrmj_app::ManualClock;

    use crate::testing::{Scripted, Step};

    let dir = tempfile::tempdir().unwrap();
    let mut app = app_with_match(dir.path());
    let clock = ManualClock::new();
    let interrupt = Key::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    let mut events = Scripted::new(&clock, [Step::Key(interrupt)]);
    ui::run(&mut app, &mut events, &clock, &mut |_| Ok(())).expect("Ctrl-C ends the loop");
}

#[test]
fn the_help_knows_the_screen_under_it_and_y_opens_the_rules() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app_with_match(dir.path());
    press(&mut app, KeyCode::Char('h'));
    assert!(
        matches!(app.reference, Some(Reference::Help(help)) if help.context() == HelpContext::Table)
    );
    press(&mut app, KeyCode::Esc);
    assert!(app.reference.is_none());
    assert!(
        app.overlay.is_none(),
        "Esc closed the help, not opened the pause menu"
    );

    press(&mut app, KeyCode::Char('y'));
    assert!(matches!(app.reference, Some(Reference::Rules(_))));
    press(&mut app, KeyCode::Char('y'));
    assert!(app.reference.is_none());
}

/// The keys were looked up in a map from key to action, built from a hash map: which of two
/// actions on one key answered changed from start to start.
#[test]
fn two_actions_on_one_key_always_do_the_same() {
    let dir = tempfile::tempdir().unwrap();
    let text = "[overlay]\nscores = \"h\"\nrecommendations = \"h\"\nrules = \"h\"";
    for _ in 0..20 {
        let mut app = app_with_match(dir.path());
        app.settings.keybinds =
            crate::ui::input::Keybinds::parse(text, "keybinds.toml".as_ref()).unwrap();
        press(&mut app, KeyCode::Char('h'));
        assert!(matches!(app.reference, Some(Reference::Help(_))));
    }
}

/// Every screen, dialog and overlay a key opens draws at any size, however small, and its
/// keys still work there.
#[test]
fn every_screen_draws_at_every_size() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use crate::screens::recordings::Kind;

    let dir = tempfile::tempdir().unwrap();
    let recordings = dir.path().join("recordings");
    std::fs::create_dir_all(&recordings).unwrap();
    let bundled = crate::paths::bundled_debug_scenarios_dir();
    for name in ["match_finished", "four_winds_abortive", "honba_carry"] {
        let file = format!("{name}.json");
        std::fs::copy(bundled.join(&file), recordings.join(&file)).unwrap();
    }
    let menu = |entry: usize| {
        let mut app = app_in(dir.path());
        for _ in 0..entry {
            press(&mut app, KeyCode::Down);
        }
        app
    };
    let listed = |kind: Kind| {
        let mut app = app_in(dir.path());
        app.open_recordings(kind).unwrap();
        press(&mut app, KeyCode::Enter);
        app
    };
    let mut starts: Vec<Box<dyn Fn() -> App>> = vec![
        Box::new(|| app_with_match(dir.path())),
        Box::new(|| listed(Kind::Saves)),
        Box::new(|| listed(Kind::Replays)),
    ];
    for entry in 0..6 {
        let menu = &menu;
        starts.push(Box::new(move || menu(entry)));
    }

    let mut keys = vec![KeyCode::Esc, KeyCode::Enter, KeyCode::Tab, KeyCode::End];
    keys.extend(('a'..='z').chain(['?', ' ']).map(KeyCode::Char));
    let mut drawn = std::collections::BTreeSet::new();
    for start in &starts {
        for &key in &keys {
            let mut app = start();
            let _ = app.handle_key(KeyEvent::new(key, KeyModifiers::NONE));
            for (width, height) in [(200, 60), (80, 24), (40, 12), (20, 5), (3, 3), (1, 1)] {
                let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
                let Ok(_) = terminal.draw(|frame| app.draw(frame));
                let _ = app.handle_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
                if width == 200 {
                    drawn.insert(terminal.backend().to_string());
                }
            }
        }
    }
    assert!(drawn.len() > 20, "only {} different screens", drawn.len());
}
