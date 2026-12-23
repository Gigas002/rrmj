use std::time::Duration;

use ratatui::crossterm::event::KeyCode;

use rrmj_core::replay::GameStatus;

use super::*;
use crate::app::tests::{app_with_match, press};
use crate::screens::table::Table;
use crate::ui;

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

/// In the second hand the seat after the first dealer deals: it is East now.
#[test]
fn the_seats_are_named_by_the_hand_being_played() {
    use rrmj_core::game::RoundWind;
    use rrmj_core::tile::Tile;

    let dir = tempfile::tempdir().unwrap();
    let mut app = app_with_match(dir.path());
    let tile = Tile::man(3);
    app.on_game_events(&[GameEvent::Drawn { seat: 1, tile }]);
    assert_eq!(app.status, "South (Right) drew 3m");
    app.on_game_events(&[
        GameEvent::ExhaustiveDraw {
            deltas: [-3000, 1000, 1000, 1000],
            tenpai: [false, true, true, true],
        },
        GameEvent::HandStarted {
            dealer: 1,
            round_wind: RoundWind::East,
            kyoku: 2,
            honba: 0,
        },
        GameEvent::Drawn { seat: 1, tile },
    ]);
    assert_eq!(app.status, "East (Right) drew 3m");
    let Some(Overlay::HandResult(result)) = &app.overlay else {
        panic!("the hand ended");
    };
    let lines = &result.summary().lines;
    assert!(
        lines.contains(&"  East (You): -3000".into()),
        "the result names them as they played it: {lines:?}"
    );
}

/// The replay is written on another thread: a failure was only logged, and quitting right
/// after the last hand could cut the write short.
#[test]
fn a_replay_that_cannot_be_written_is_reported() {
    let dir = tempfile::tempdir().unwrap();
    let finished = crate::paths::bundled_debug_scenarios_dir().join("match_finished.json");
    let recording = recordings::read(&finished).unwrap();
    let end_match = |app: &mut App| {
        let timers = rrmj_app::Timers::default();
        app.open_match(Match::from_recording(&recording, 0, timers).unwrap());
        app.finalize_finished_match();
    };

    let mut app = app_with_match(dir.path());
    end_match(&mut app);
    app.finish_replay_write().unwrap();
    assert_eq!(app.library().list(GameStatus::Finished).unwrap().len(), 1);

    let file = dir.path().join("a file, not a directory");
    std::fs::write(&file, "").unwrap();
    app.settings.recordings_dir = Some(file);
    end_match(&mut app);
    let err = app.finish_replay_write().unwrap_err().to_string();
    assert!(err.starts_with("cannot write"), "{err}");

    end_match(&mut app);
    while app.replay_write.as_ref().is_some_and(|w| !w.is_finished()) {
        std::thread::yield_now();
    }
    ui::Screen::update(&mut app, Duration::ZERO);
    assert!(app.status.contains("cannot write"), "{}", app.status);
}
