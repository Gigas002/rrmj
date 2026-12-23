use std::fs;
use std::path::PathBuf;

use rrmj_core::replay::{GameRecording, GameStatus};
use tempfile::TempDir;

use super::*;

const DEALER_TSUMO: &str = include_str!("../../../../examples/scenarios/dealer_tsumo.json");
const MATCH_FINISHED: &str = include_str!("../../../../examples/scenarios/match_finished.json");

fn parse(text: &str) -> GameRecording {
    from_json(text, "<test>").expect("parse recording")
}

#[test]
fn a_fixture_parses_and_validates() {
    let recording = parse(DEALER_TSUMO);
    recording.validate().unwrap();
    assert_eq!(recording.game_status, GameStatus::InProgress);
}

#[test]
fn json_round_trips() {
    let recording = parse(DEALER_TSUMO);
    assert_eq!(parse(&to_json(&recording).unwrap()), recording);
}

#[test]
fn top_level_assertions_move_under_assertions_and_the_version_rises() {
    let mut value: serde_json::Value = serde_json::from_str(DEALER_TSUMO).unwrap();
    let object = value.as_object_mut().unwrap();
    let assertions = object.remove("assertions").expect("fixture has assertions");
    for (key, field) in assertions.as_object().unwrap() {
        object.insert(key.clone(), field.clone());
    }
    object.insert("format_version".into(), 1.into());

    let migrated = parse(&value.to_string());
    let current = parse(DEALER_TSUMO);
    assert_eq!(migrated.assertions, current.assertions);
    assert_eq!(migrated.format_version, FORMAT_VERSION);
}

#[test]
fn text_that_is_not_a_recording_names_its_origin() {
    let err = from_json("{\"hello\": 1}", "/saves/other.json").unwrap_err();
    assert!(matches!(err, Error::Format { .. }));
    assert!(
        err.to_string()
            .starts_with("/saves/other.json: not a recording")
    );
    assert!(from_json("{", "<text>").is_err());
}

#[test]
fn write_then_read_round_trips_and_creates_the_directory() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("nested").join("export.rrmj.json");
    let recording = parse(DEALER_TSUMO);
    write(&path, &recording).unwrap();
    assert_eq!(read(&path).unwrap(), recording);
}

#[test]
fn write_replaces_atomically() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("save.json");
    let recording = parse(DEALER_TSUMO);
    write(&path, &recording).unwrap();
    write(&path, &recording).unwrap();

    let names: Vec<_> = fs::read_dir(tmp.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(names, ["save.json"], "no temporary file left behind");
}

#[test]
fn write_in_background_reports_through_its_handle() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("replay.rrmj.json");
    let recording = parse(MATCH_FINISHED);
    let handle = write_in_background(path.clone(), &recording).unwrap();
    handle.join().unwrap().unwrap();
    assert_eq!(read(&path).unwrap(), recording);

    // A file where the directory should be: the error names it.
    let blocked = tmp.path().join("file");
    fs::write(&blocked, "").unwrap();
    let handle = write_in_background(blocked.join("replay.json"), &recording).unwrap();
    let err = handle.join().unwrap().unwrap_err();
    assert!(matches!(err, Error::Write { path, .. } if path == blocked));
}

#[test]
fn reading_a_missing_file_names_it() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("gone.json");
    let err = read(&path).unwrap_err();
    assert!(matches!(&err, Error::Read { path: p, .. } if *p == path));
}

#[test]
fn with_extension_appends_the_suffix_only_when_missing() {
    assert_eq!(
        with_extension(PathBuf::from("/x/my-export")),
        PathBuf::from("/x/my-export.rrmj.json")
    );
    assert_eq!(
        with_extension(PathBuf::from("/x/already.rrmj.json")),
        PathBuf::from("/x/already.rrmj.json")
    );
    assert_eq!(
        with_extension(PathBuf::from("/x/a.json")),
        PathBuf::from("/x/a.json")
    );
}

#[test]
fn the_library_lists_by_status() {
    let tmp = TempDir::new().unwrap();
    let library = Library::new(tmp.path().join("recordings"));
    fs::create_dir_all(library.dir()).unwrap();
    fs::write(library.dir().join("active.json"), DEALER_TSUMO).unwrap();
    let mut finished = parse(DEALER_TSUMO);
    finished.game_status = GameStatus::Finished;
    write(&library.dir().join("done.json"), &finished).unwrap();

    let saves = library.list(GameStatus::InProgress).unwrap();
    assert_eq!(saves.len(), 1);
    assert!(saves[0].path.ends_with("active.json"));

    let replays = library.list(GameStatus::Finished).unwrap();
    assert_eq!(replays.len(), 1);
    assert!(replays[0].path.ends_with("done.json"));
    let detail = &replays[0].detail;
    assert!(detail.starts_with("1 hand · "), "{detail}");
}

#[test]
fn the_library_skips_unreadable_files() {
    let tmp = TempDir::new().unwrap();
    let library = Library::new(tmp.path().to_path_buf());
    fs::write(tmp.path().join("good.json"), DEALER_TSUMO).unwrap();
    // A save cut off mid-write, a JSON file that isn't a recording, and not JSON at all.
    fs::write(
        tmp.path().join("truncated.json"),
        &DEALER_TSUMO[..DEALER_TSUMO.len() / 2],
    )
    .unwrap();
    fs::write(tmp.path().join("other.json"), "{\"hello\": 1}").unwrap();
    fs::write(tmp.path().join("notes.txt"), "not a recording").unwrap();

    let saves = library.list(GameStatus::InProgress).unwrap();
    assert_eq!(saves.len(), 1);
    assert!(saves[0].path.ends_with("good.json"));
    assert!(library.list(GameStatus::Finished).unwrap().is_empty());
}

#[test]
fn a_missing_library_directory_is_empty_and_not_created() {
    let tmp = TempDir::new().unwrap();
    let library = Library::new(tmp.path().join("missing"));
    assert!(library.list(GameStatus::InProgress).unwrap().is_empty());
    assert!(!library.dir().exists());
}

#[test]
fn an_unlistable_library_names_its_directory() {
    let tmp = TempDir::new().unwrap();
    let file = tmp.path().join("file");
    fs::write(&file, "").unwrap();
    let err = Library::new(file.clone())
        .list(GameStatus::InProgress)
        .unwrap_err();
    assert!(matches!(err, Error::List { path, .. } if path == file));
}

#[test]
fn an_entry_takes_the_recordings_id_or_else_the_file_stem() {
    let mut recording = parse(DEALER_TSUMO);
    recording.meta.recording_id = Some("match-7".into());
    let entry = RecordingEntry::new(Path::new("/r/x.json"), &recording);
    assert_eq!(entry.recording_id, "match-7");

    recording.meta.recording_id = None;
    // `x.rrmj` as the id saved `x.rrmj.json` again as `x.rrmj.rrmj.json`, beside it.
    for name in ["/r/x.json", "/r/x.rrmj.json"] {
        let entry = RecordingEntry::new(Path::new(name), &recording);
        assert_eq!(entry.recording_id, "x");
    }
}

#[test]
fn path_for_names_a_recording_file() {
    let library = Library::new(PathBuf::from("/r"));
    assert_eq!(
        library.path_for("match-7"),
        PathBuf::from("/r/match-7.rrmj.json")
    );
}

#[test]
fn path_for_keeps_any_id_inside_the_library() {
    let library = Library::new("/data/recordings".into());
    let name = |id: &str| library.path_for(id).file_name().unwrap().to_owned();
    assert_eq!(library.path_for("../x").parent(), Some(library.dir()));
    assert_eq!(name("../x"), "_x.rrmj.json");
    assert_eq!(name("/etc/passwd"), "_etc_passwd.rrmj.json");
    assert_eq!(name("..."), "recording.rrmj.json");
    assert_eq!(name("match-7.v2"), "match-7.v2.rrmj.json");
}

#[test]
fn unused_path_for_adds_a_number_when_the_name_is_taken() {
    let tmp = TempDir::new().unwrap();
    let library = Library::new(tmp.path().to_path_buf());
    assert_eq!(library.unused_path_for("a"), library.path_for("a"));
    fs::write(library.path_for("a"), "x").unwrap();
    assert_eq!(
        library.unused_path_for("a"),
        tmp.path().join("a-2.rrmj.json")
    );
    fs::write(tmp.path().join("a-2.rrmj.json"), "x").unwrap();
    assert_eq!(
        library.unused_path_for("a"),
        tmp.path().join("a-3.rrmj.json")
    );
}
