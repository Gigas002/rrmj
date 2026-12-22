use std::time::Duration;

use rrmj_core::ai::Difficulty;
use rrmj_core::replay::GameStatus;
use tempfile::TempDir;

use super::*;

const MS: fn(u64) -> Duration = Duration::from_millis;

fn new_match(human_seat: usize, timers: Timers) -> Match {
    let setup = MatchSetup::new(Difficulty::Easy, human_seat, timers);
    Match::new(&setup, RulesConfig::standard(), 42).expect("new match")
}

fn fixture(name: &str) -> GameRecording {
    let path = format!(
        "{}/../../examples/scenarios/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    crate::recordings::read(std::path::Path::new(&path)).expect("fixture")
}

#[test]
fn a_cpu_waits_its_delay_between_steps() {
    // The dealer (East) is a CPU; the human sits South.
    let mut game = new_match(1, Timers::new(300, 0, 0));
    assert!(!game.step_cpus(MS(0)).unwrap().is_empty());
    let before = game.game().events().len();
    assert!(game.step_cpus(MS(299)).unwrap().is_empty());
    assert_eq!(game.game().events().len(), before);
    if game.game().pending_seat() == Some(0) {
        assert!(!game.step_cpus(MS(300)).unwrap().is_empty());
    }
}

#[test]
fn without_a_delay_cpus_run_until_the_human_or_the_hand_end() {
    let mut game = new_match(1, Timers::new(0, 0, 0));
    let events = game.step_cpus(MS(0)).unwrap();
    assert!(!events.is_empty());
    let hand_ended = text::summary_from_events(&events).is_some();
    assert!(game.is_human_turn() || hand_ended || game.game().is_ended());
}

#[test]
fn the_turn_timer_discards_for_the_human() {
    // The human is the dealer (14 tiles, discarding first), with a 5 s turn timer.
    let mut game = new_match(0, Timers::new(0, 5_000, 0));
    assert!(game.is_human_turn());
    assert!(game.run_decision(MS(1_000)).unwrap().is_empty());
    let timer = game
        .decision_timer(TimerKind::Turn, MS(2_000))
        .expect("timer runs");
    assert_eq!((timer.remaining_ms, timer.total_ms), (4_000, 5_000));
    assert!(game.run_decision(MS(5_999)).unwrap().is_empty());

    let timed_out = game.run_decision(MS(6_000)).unwrap();
    assert!(
        timed_out.iter().any(|e| matches!(
            e,
            Event::Discarded { seat: 0, .. } | Event::Won { seat: 0, .. }
        )),
        "{timed_out:?}"
    );
}

#[test]
fn the_humans_draw_is_taken_at_once() {
    let mut game = new_match(0, Timers::new(0, 0, 0));
    let discard = game.action_menu().discards[0];
    game.act_pending(Action::Discard(discard)).unwrap();
    // Play on, passing every call, until the human must draw.
    for _ in 0..100 {
        let phase = game.game().hand().phase();
        if game.is_human_turn() && phase == HandPhase::Draw {
            let drawn = game.run_decision(MS(0)).unwrap();
            assert!(
                matches!(drawn.as_slice(), [Event::Drawn { seat: 0, .. }, ..]),
                "{drawn:?}"
            );
            return;
        }
        if game.is_human_turn() && phase == HandPhase::Reaction {
            game.act_pending(Action::Pass).unwrap();
        }
        assert!(
            !game.game().hand().is_ended(),
            "seed 42: no win before the human draws"
        );
        game.run_decision(MS(0)).unwrap();
        game.step_cpus(MS(0)).unwrap();
    }
    panic!("the human never had to draw");
}

#[test]
fn holding_restarts_the_timer_in_full() {
    let mut game = new_match(0, Timers::new(0, 5_000, 0));
    game.run_decision(MS(0)).unwrap();
    game.hold();
    assert_eq!(game.decision_timer(TimerKind::Turn, MS(1)), None);
    assert!(game.run_decision(MS(4_000)).unwrap().is_empty());
    assert!(game.run_decision(MS(8_999)).unwrap().is_empty());
    assert!(!game.run_decision(MS(9_000)).unwrap().is_empty());
}

#[test]
fn an_action_out_of_turn_is_refused() {
    let mut game = new_match(0, Timers::new(0, 0, 0));
    assert!(game.act_pending(Action::Ron).is_err());
}

#[test]
fn saving_records_progress_and_the_path() {
    let tmp = TempDir::new().unwrap();
    let library = Library::new(tmp.path().join("recordings"));
    let mut game = new_match(0, Timers::new(0, 0, 0));
    assert!(game.has_unsaved_progress());
    assert_eq!(
        game.default_save_path(&library),
        library.path_for("match-42")
    );

    let path = tmp.path().join("mine.rrmj.json");
    game.save(&path, "100").unwrap();
    assert!(!game.has_unsaved_progress());
    assert_eq!(game.default_save_path(&library), path);
    let saved = crate::recordings::read(&path).unwrap();
    assert_eq!(saved.meta.recording_id.as_deref(), Some("match-42"));
    assert_eq!(saved.meta.created_at.as_deref(), Some("100"));
    assert_eq!(saved.game_status, GameStatus::InProgress);

    // Later captures keep the creation time.
    let later = game.capture("200");
    assert_eq!(later.meta.created_at.as_deref(), Some("100"));
    assert_eq!(later.meta.updated_at.as_deref(), Some("200"));

    let discard = game.action_menu().discards[0];
    game.act_pending(Action::Discard(discard)).unwrap();
    assert!(game.has_unsaved_progress());
}

#[test]
fn a_save_that_cannot_be_written_names_its_path() {
    let tmp = TempDir::new().unwrap();
    let blocked = tmp.path().join("file");
    std::fs::write(&blocked, "").unwrap();
    let mut game = new_match(0, Timers::default());
    let err = game.save(&blocked.join("save.json"), "1").unwrap_err();
    assert!(matches!(err, Error::Write { path, .. } if path == blocked));
    assert!(game.has_unsaved_progress());
}

#[test]
fn a_resumed_save_keeps_its_file_and_seat() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("save.json");
    crate::recordings::write(&path, &fixture("dealer_tsumo")).unwrap();
    let entry = crate::recordings::RecordingEntry::new(&path, &fixture("dealer_tsumo"));
    let mut resume = ResumeSetup::new(entry, fixture("dealer_tsumo"), 0, Timers::default());
    resume.cycle_seat();
    let seat = resume.selected_seat;

    let game = Match::resume_save(resume).unwrap();
    assert_eq!(game.human_seat(), seat);
    assert!(!game.has_unsaved_progress());
    assert_eq!(
        game.default_save_path(&Library::new(tmp.path().into())),
        path
    );
}

#[test]
fn a_scenario_is_saved_under_its_own_id() {
    let mut recording = fixture("pinfu_ron");
    recording.meta.recording_id = None;
    let seed = recording.seed;
    let entry = crate::scenarios::ScenarioEntry::new("s.json".into(), &recording);
    let resume = ResumeSetup::from_scenario(entry, recording, 0, Timers::default());
    let game = Match::start_scenario(resume).unwrap();
    let captured = game.capture("1");
    assert_eq!(captured.meta.recording_id, Some(format!("scenario-{seed}")));
}

#[test]
fn a_finished_match_writes_its_replay_once() {
    let tmp = TempDir::new().unwrap();
    let library = Library::new(tmp.path().to_path_buf());
    let recording = fixture("match_finished");
    let mut game = Match::from_recording(&recording, 0, Timers::default()).unwrap();
    assert!(game.game().is_ended());
    assert!(!game.has_unsaved_progress());
    assert_eq!(game.settle().unwrap(), None);

    let handle = game.write_replay(&library, "5").expect("written");
    handle.join().unwrap().unwrap();
    let replays = library.list(GameStatus::Finished).unwrap();
    assert_eq!(replays.len(), 1);
    assert_eq!(
        replays[0].path,
        library.path_for(&format!("match-{}", recording.seed))
    );
}

#[test]
fn a_running_match_writes_no_replay() {
    let tmp = TempDir::new().unwrap();
    let mut game = new_match(0, Timers::default());
    assert!(
        game.write_replay(&Library::new(tmp.path().into()), "1")
            .is_none()
    );
    assert_eq!(game.settle().unwrap(), None);
}

#[test]
fn a_hand_that_ended_before_the_save_is_settled() {
    let recording = fixture("four_winds_abortive");
    let mut game = Match::from_recording(&recording, 0, Timers::default()).unwrap();
    let (reason, events) = game.settle().unwrap().expect("the ended hand settles");
    assert!(
        matches!(reason, HandEndReason::AbortiveDraw(_)),
        "{reason:?}"
    );
    assert!(!events.is_empty());
    assert!(
        game.game().pending_seat().is_some(),
        "the next hand is dealt"
    );
    assert_eq!(game.settle().unwrap(), None);
}

/// A scenario's `recording_id` comes from its file. Joined into the library's directory as
/// it was, `../escaped` or an absolute path wrote the replay outside the library, and the
/// id of an existing save overwrote that save.
#[test]
fn a_scenarios_replay_stays_in_the_library_and_overwrites_nothing() {
    let tmp = TempDir::new().unwrap();
    let library = Library::new(tmp.path().join("recordings"));
    let outside = tmp.path().join("outside");
    let existing = library.path_for("my-save");
    std::fs::create_dir_all(library.dir()).unwrap();
    std::fs::write(&existing, "keep me").unwrap();
    for id in [
        "../escaped".to_owned(),
        format!("{}", outside.display()),
        "my-save".to_owned(),
    ] {
        let mut recording = fixture("match_finished");
        recording.meta.recording_id = Some(id.clone());
        let entry = crate::scenarios::ScenarioEntry::new("s.json".into(), &recording);
        let resume = ResumeSetup::from_scenario(entry, recording, 0, Timers::default());
        let mut game = Match::start_scenario(resume).unwrap();
        let handle = game.write_replay(&library, "5").expect("written");
        handle.join().unwrap().unwrap();
        assert!(!tmp.path().join("escaped.rrmj.json").exists(), "{id}");
        assert!(!outside.with_extension("rrmj.json").exists(), "{id}");
    }
    assert_eq!(std::fs::read_to_string(&existing).unwrap(), "keep me");
    let replays = library.list(GameStatus::Finished).unwrap();
    assert_eq!(replays.len(), 3);
    assert!(
        replays
            .iter()
            .all(|r| r.path.parent() == Some(library.dir()))
    );
}
