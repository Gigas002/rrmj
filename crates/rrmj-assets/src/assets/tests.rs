use super::*;
use crate::error::Error;

/// The smallest cheatsheet.
pub(crate) const CHEATSHEET: &str = "title = \"T\"\nfooter = \"F\"\nsection = []\n";

/// An assets folder with the smallest English cheatsheet and `files`, each a path in it and
/// its text.
pub(crate) fn assets(files: &[(&str, &str)]) -> (tempfile::TempDir, Assets) {
    let dir = tempfile::tempdir().unwrap();
    let cheatsheet = ("cheatsheet/en.toml", CHEATSHEET);
    for (path, text) in [cheatsheet].iter().chain(files) {
        let path = dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let assets = Assets::open(dir.path()).unwrap();
    (dir, assets)
}

#[test]
fn the_named_folder_or_the_one_beside_the_program() {
    let dir = tempfile::tempdir().unwrap();
    let program = dir.path().join("rrmj-ratatui");
    let beside = dir.path().join("assets");
    let missing = Assets::beside(&program).unwrap_err().to_string();
    assert_eq!(
        missing,
        format!("no assets folder at {}", beside.display()),
        "it says where it looked"
    );
    fs::create_dir(&beside).unwrap();
    assert_eq!(Assets::beside(&program).unwrap().dir(), beside);
    assert_eq!(Assets::find(Some(&beside)).unwrap().dir(), beside);
    let named = Assets::find(Some(&program)).unwrap_err();
    assert!(matches!(named, Error::NotFound(path) if path == program));
}

#[test]
fn every_file_of_a_language_and_english_behind_it() {
    let (_dir, assets) = assets(&[
        ("locales/en/a.ftl", "ok = OK\n"),
        ("locales/en/b.ftl", "back = Back\n"),
        ("locales/en/notes.txt", "= not Fluent"),
        ("locales/de/a.ftl", "ok = Gut\n"),
    ]);
    assert_eq!(assets.languages().unwrap(), ["de", "en"]);
    let english = assets.texts("en").unwrap();
    assert_eq!(english.plain("ok"), Some("OK"));
    assert_eq!(english.plain("back"), Some("Back"));
    let german = assets.texts("de").unwrap();
    assert_eq!(german.language(), "de");
    assert_eq!(german.plain("ok"), Some("Gut"));
    assert_eq!(german.plain("back"), Some("Back"));
}

#[test]
fn a_language_that_is_not_there_lists_those_that_are() {
    let (dir, assets) = assets(&[
        ("locales/en/a.ftl", ""),
        ("locales/de/a.ftl", ""),
        ("secret/a.ftl", "ok = OK\n"),
    ]);
    for wrong in ["fr", "", ".", "..", "../secret", "en/"] {
        let error = assets.texts(wrong).unwrap_err().to_string();
        let at = dir.path().join("locales");
        let expected = format!(
            "no language `{wrong}` in {} (there is: de, en)",
            at.display()
        );
        assert_eq!(error, expected);
    }
}

#[test]
fn a_wrong_or_unreadable_file_is_named() {
    let (dir, assets) = assets(&[("locales/en/a.ftl", "ok = { $x\n")]);
    let error = assets.texts("en").unwrap_err().to_string();
    let file = dir.path().join("locales/en/a.ftl");
    assert!(error.starts_with(&file.display().to_string()), "{error}");

    fs::write(&file, b"ok = \xff").unwrap();
    let error = assets.texts("en").unwrap_err().to_string();
    assert!(error.starts_with("cannot read "), "{error}");
    assert!(error.contains("a.ftl"), "{error}");
}

#[test]
fn the_cheatsheet_of_the_language_or_the_english_one() {
    let german = CHEATSHEET.replace('T', "Regeln");
    let (dir, assets) = assets(&[
        ("locales/en/a.ftl", ""),
        ("locales/de/a.ftl", ""),
        ("locales/fr/a.ftl", ""),
        ("cheatsheet/de.toml", &german),
        ("secret.toml", CHEATSHEET),
    ]);
    assert_eq!(assets.cheatsheet("de").unwrap().title, "Regeln");
    assert_eq!(assets.cheatsheet("fr").unwrap().title, "T");
    let outside = assets.cheatsheet("../secret").unwrap_err();
    assert!(matches!(outside, Error::NoLanguage { .. }));

    fs::remove_file(dir.path().join("cheatsheet/en.toml")).unwrap();
    let error = assets.cheatsheet("fr").unwrap_err().to_string();
    assert!(error.contains("en.toml"), "{error}");
}
