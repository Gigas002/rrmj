use super::*;
use crate::assets::tests::assets;

const ENGLISH: (&str, &str) = ("locales/en/a.ftl", "ok = OK\n");

#[test]
fn the_files_a_game_reads_are_copied() {
    let (_dir, assets) = assets(&[
        ENGLISH,
        ("locales/de/b.ftl", "ok = Gut\n"),
        ("media/tiles/1m.svg", "<svg/>"),
    ]);
    let parent = tempfile::tempdir().unwrap();
    let out = parent.path().join("release/assets");
    let reports = ship(&assets, &out).unwrap();
    assert_eq!(reports.len(), 2);
    let shipped = Assets::open(&out).unwrap();
    assert_eq!(check(&shipped).unwrap(), reports);
    assert_eq!(shipped.texts("de").unwrap().plain("ok"), Some("Gut"));
    assert!(out.join("media/tiles/1m.svg").is_file());
}

#[test]
fn a_folder_with_something_in_it_is_left_alone() {
    let (_dir, assets) = assets(&[ENGLISH]);
    let out = tempfile::tempdir().unwrap();
    fs::write(out.path().join("mine"), "").unwrap();
    let errors = ship(&assets, out.path()).unwrap_err();
    assert!(matches!(errors.as_slice(), [Error::NotEmpty(path)] if path == out.path()));
    assert_eq!(list(out.path()).unwrap().len(), 1);
}

#[test]
fn wrong_assets_are_not_shipped() {
    let (_dir, assets) = assets(&[ENGLISH, ("readme.txt", "")]);
    let out = tempfile::tempdir().unwrap();
    assert!(ship(&assets, out.path()).is_err());
    assert!(list(out.path()).unwrap().is_empty());
}
