use ratatui::crossterm::event::KeyCode;

use super::*;
use crate::app::tests::{app_in, press};
use crate::screens::recordings::Kind as RecordingsKind;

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
