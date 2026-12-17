use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use rrmj_core::ai::Difficulty;

use super::*;

fn press(app: &mut App, code: KeyCode) {
    app.handle_key(KeyEvent::new(code, KeyModifiers::NONE))
        .expect("key handled");
}

fn app_in(dir: &std::path::Path) -> App {
    let settings = Settings {
        recordings_dir: Some(dir.join("recordings")),
        scenarios_dir: Some(dir.join("scenarios")),
        ..Settings::default()
    };
    App::new(settings)
}

/// A match with the human in seat 0 and three CPUs, nothing played yet.
fn app_with_match(dir: &std::path::Path) -> App {
    let mut app = app_in(dir);
    let form = NewGame::new(Difficulty::Easy, 0, rrmj_app::Timers::new(0, 0, 0));
    app.start_match(form.into_setup()).expect("match starts");
    app
}

#[test]
fn leaving_an_unsaved_match_needs_a_second_press() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app_with_match(dir.path());

    press(&mut app, KeyCode::Char('m'));
    assert_eq!(app.screen, Screen::Table, "first press only warns");
    assert!(app.status.contains("Unsaved"), "{}", app.status);
    press(&mut app, KeyCode::Char('m'));
    assert_eq!(app.screen, Screen::MainMenu);

    let mut app = app_with_match(dir.path());
    press(&mut app, KeyCode::Char('q'));
    assert!(!app.quit);
    press(&mut app, KeyCode::Char('q'));
    assert!(app.quit);
}

#[test]
fn another_key_cancels_a_pending_leave() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app_with_match(dir.path());

    press(&mut app, KeyCode::Char('m'));
    press(&mut app, KeyCode::Char('h'));
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Char('m'));
    assert_eq!(app.screen, Screen::Table, "the leave had to be armed again");
}

#[test]
fn a_saved_match_leaves_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app_with_match(dir.path());

    // Pause menu → Export save → accept the default path.
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    assert!(
        matches!(app.overlay, Some(Overlay::Save { .. })),
        "the save prompt"
    );
    press(&mut app, KeyCode::Enter);
    assert!(app.status.starts_with("Saved to"), "{}", app.status);
    assert!(
        matches!(&app.overlay, Some(Overlay::Pause(p)) if p.selected() == pause::Item::Save),
        "back to the pause menu, on its save entry"
    );

    press(&mut app, KeyCode::Char('m'));
    assert_eq!(app.screen, Screen::MainMenu);
}

#[test]
fn a_corrupt_save_does_not_break_the_menus() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app_in(dir.path());
    let recordings = dir.path().join("recordings");
    std::fs::create_dir_all(&recordings).unwrap();
    std::fs::write(
        recordings.join("match-1.json"),
        "{\"format_version\": 3, \"ti",
    )
    .unwrap();

    for kind in [RecordingsKind::Saves, RecordingsKind::Replays] {
        app.open_recordings(kind).expect("the list opens");
        let Menu::Recordings(list) = &app.menu else {
            panic!("not a list: {:?}", app.menu);
        };
        assert!(list.entries().is_empty());
    }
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

/// Opens the bundled scenario `name` through the Scenarios menu with keys.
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
fn a_setting_applies_at_once_and_esc_saves_and_closes() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app_in(dir.path());
    let config = dir.path().join("config.toml");
    app.settings.config_path = Some(config.clone());
    app.choose(MainMenuItem::Settings).unwrap();
    let before = app.theme().id;
    press(&mut app, KeyCode::Enter);
    assert_ne!(
        app.theme().id,
        before,
        "the theme changed while the dialog is open"
    );
    press(&mut app, KeyCode::Esc);
    assert!(app.dialog.is_none());
    let saved = std::fs::read_to_string(&config).expect("config written");
    assert!(
        saved.contains(&format!("theme = \"{}\"", app.settings.theme)),
        "{saved}"
    );
}

#[test]
fn the_human_discards_with_keys() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app_with_match(dir.path());
    let mut now = Duration::ZERO;
    while !app.is_human_pending() && now < Duration::from_secs(60) {
        now += ui::FRAME;
        ui::Screen::update(&mut app, now);
    }
    assert!(app.is_human_pending(), "the dealer's turn comes");
    let river = |app: &App| app.player_view().unwrap().seats[0].discards.len();
    assert_eq!(river(&app), 0);
    press(&mut app, KeyCode::Char('d'));
    assert_eq!(app.table.mode(), crate::screens::table::Mode::Discard);
    press(&mut app, KeyCode::Enter);
    assert_eq!(river(&app), 1, "{}", app.status);
    assert_eq!(app.table, Table::default(), "the choice is over");
}

#[test]
fn the_final_scores_wait_for_the_last_hand_result() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app_with_match(dir.path());
    let scores = [31_000, 24_000, 25_000, 20_000];
    app.on_game_events(&[
        GameEvent::ExhaustiveDraw {
            deltas: [0; 4],
            tenpai: [false; 4],
        },
        GameEvent::GameEnded { scores },
    ]);
    assert!(
        matches!(app.overlay, Some(Overlay::HandResult(_))),
        "the hand first"
    );

    press(&mut app, KeyCode::Enter);
    assert!(
        matches!(&app.overlay, Some(Overlay::MatchOver(over)) if over.scores() == scores),
        "then the final scores"
    );
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.screen, Screen::MainMenu);
}

#[test]
fn a_replay_opens_from_its_list_steps_and_goes_back() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = app_in(dir.path());
    let recordings = dir.path().join("recordings");
    std::fs::create_dir_all(&recordings).unwrap();
    std::fs::copy(
        crate::paths::bundled_debug_scenarios_dir().join("match_finished.json"),
        recordings.join("match_finished.rrmj.json"),
    )
    .unwrap();
    app.open_recordings(RecordingsKind::Replays)
        .expect("the list opens");
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.screen, Screen::Replay, "{}", app.status);

    press(&mut app, KeyCode::Right);
    assert_ne!(app.status, "Match start", "a step was played");
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.screen, Screen::MainMenu);
    assert!(app.replay.is_none());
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
