use std::fs;
use std::path::PathBuf;

use tempfile::TempDir;

use super::*;

const DEALER_TSUMO: &str = include_str!("../../../../examples/scenarios/dealer_tsumo.json");
const PINFU_RON: &str = include_str!("../../../../examples/scenarios/pinfu_ron.json");
const MATCH_FINISHED: &str = include_str!("../../../../examples/scenarios/match_finished.json");

fn bundled() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/scenarios")
}

#[test]
fn the_bundled_scenarios_list() {
    let entries = list(&bundled()).unwrap();
    assert!(!entries.is_empty());
}

#[test]
fn a_missing_directory_has_no_scenarios() {
    let tmp = TempDir::new().unwrap();
    assert!(list(&tmp.path().join("does-not-exist")).unwrap().is_empty());
}

#[test]
fn an_entry_uses_the_title_tags_and_description() {
    let tmp = TempDir::new().unwrap();
    fs::write(tmp.path().join("match_finished.json"), MATCH_FINISHED).unwrap();
    fs::write(tmp.path().join("broken.json"), "{").unwrap();
    let entries = list(tmp.path()).unwrap();
    assert_eq!(entries.len(), 1, "the broken file is skipped");
    assert_eq!(entries[0].id, "match_finished");
    assert_eq!(entries[0].title, "Match finished");
    assert_eq!(entries[0].tags, vec!["match-flow"]);
    assert!(entries[0].description.contains("completed"));
}

#[test]
fn load_reads_and_validates() {
    let (entry, recording) = load(&bundled().join("dealer_tsumo.json")).unwrap();
    assert_eq!(entry.id, "dealer_tsumo");
    recording.validate().unwrap();
}

#[test]
fn load_tries_the_json_extension() {
    let (entry, _) = load(&bundled().join("dealer_tsumo")).unwrap();
    assert_eq!(entry.id, "dealer_tsumo");
}

#[test]
fn load_names_a_missing_file() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("nothing.json");
    assert!(matches!(load(&path), Err(Error::Read { path: p, .. }) if p == path));
}

#[test]
fn import_copies_without_clobbering() {
    let tmp = TempDir::new().unwrap();
    let outside = tmp.path().join("downloads");
    let dir = tmp.path().join("scenarios");
    fs::create_dir_all(&outside).unwrap();

    let source = outside.join("hand.json");
    fs::write(&source, DEALER_TSUMO).unwrap();
    let copied = import(&dir, &source).unwrap();
    assert_eq!(copied, dir.join("hand.json"));
    assert_eq!(fs::read_to_string(&copied).unwrap(), DEALER_TSUMO);

    // Same content again: no duplicate.
    assert_eq!(import(&dir, &source).unwrap(), copied);

    // Same name, different content: a new name, the first file untouched.
    fs::write(&source, PINFU_RON).unwrap();
    let second = import(&dir, &source).unwrap();
    assert_eq!(second, dir.join("hand-2.json"));
    assert_eq!(fs::read_to_string(&copied).unwrap(), DEALER_TSUMO);

    // A file already in the directory stays where it is.
    assert_eq!(import(&dir, &second).unwrap(), second);
}

#[test]
fn import_names_a_missing_source() {
    let tmp = TempDir::new().unwrap();
    let source = tmp.path().join("gone.json");
    let err = import(&tmp.path().join("scenarios"), &source).unwrap_err();
    assert!(matches!(err, Error::Read { path, .. } if path == source));
}

#[test]
fn tags_and_filtering() {
    let entry = |id: &str, tags: &[&str]| ScenarioEntry {
        path: PathBuf::from(id),
        id: id.into(),
        title: id.into(),
        description: String::new(),
        tags: tags.iter().map(|t| (*t).to_owned()).collect(),
    };
    let entries = [
        entry("a", &["yaku", "calls"]),
        entry("b", &["calls"]),
        entry("c", &[]),
    ];
    assert_eq!(all_tags(&entries), ["calls", "yaku"]);
    assert_eq!(filter_by_tag(&entries, None).len(), 3);
    let calls: Vec<_> = filter_by_tag(&entries, Some("calls"))
        .iter()
        .map(|e| e.id.as_str())
        .collect();
    assert_eq!(calls, ["a", "b"]);
    assert!(filter_by_tag(&entries, Some("none")).is_empty());
}
