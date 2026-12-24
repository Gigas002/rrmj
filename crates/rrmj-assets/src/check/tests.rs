use super::*;
use crate::assets::tests::{CHEATSHEET, assets};

fn errors(assets: &Assets) -> Vec<String> {
    let errors = check(assets).unwrap_err();
    let root = format!("{}/", assets.dir().display());
    let text = |error: &Error| error.to_string().replace(&root, "");
    errors.iter().map(text).collect()
}

#[test]
fn what_each_language_has() {
    let (_dir, assets) = assets(&[
        ("locales/en/a.ftl", "ok = OK\nhi = Hi { $name }\n"),
        ("locales/de/a.ftl", "hi = Hallo\n"),
    ]);
    let reports = check(&assets).unwrap();
    assert_eq!(
        reports,
        [
            LanguageReport {
                language: "en".into(),
                texts: 2,
                untranslated: vec![],
                cheatsheet: true,
            },
            LanguageReport {
                language: "de".into(),
                texts: 1,
                untranslated: vec!["ok".into()],
                cheatsheet: false,
            },
        ]
    );
}

#[test]
fn every_error_is_reported() {
    let (_dir, assets) = assets(&[
        ("locales/en/a.ftl", "ok = OK\nhi = Hi { $name }\n"),
        ("locales/de/a.ftl", "\nokay = Gut\nhi = Hallo { $who }\n"),
        ("locales/fr/a.ftl", "ok = 1\nok = 2\n"),
        ("locales/fr/b.flt", ""),
        ("local/en/a.ftl", ""),
        ("cheatsheet/de.toml", "title = 1\n"),
        ("cheatsheet/xx.toml", CHEATSHEET),
    ]);
    assert_eq!(
        errors(&assets),
        [
            "locales/de/a.ftl: line 3: `hi` has no argument `$who`",
            "locales/de/a.ftl: line 2: `okay` is not a text of the game (English has none)",
            "cheatsheet/de.toml: line 1: invalid type: integer `1`, expected a string",
            "locales/fr/a.ftl: line 2: `ok` is defined twice",
            "cheatsheet/xx.toml: not an asset the game reads",
            "local/en/a.ftl: not an asset the game reads",
            "locales/fr/b.flt: not an asset the game reads",
        ]
    );
}

#[test]
fn without_english_there_is_no_game() {
    let (_dir, assets) = assets(&[("locales/de/a.ftl", "ok = Gut\n")]);
    assert_eq!(
        errors(&assets),
        [format!(
            "no language `en` in {} (there is: de)",
            assets.dir().join("locales").display()
        )
        .replace(&format!("{}/", assets.dir().display()), "")]
    );
}

#[test]
fn media_and_pack_files_are_accepted_and_unknown_extensions_are_stray() {
    let (_dir, assets) = assets(&[
        ("locales/en/a.ftl", "ok = OK\n"),
        ("media/tiles/1m.svg", "<svg/>"),
        ("packs/sample/pack.toml", "name = \"sample\"\n"),
        ("packs/sample/seats/east.png", ""),
        ("packs/sample/models/char/char.model3.json", "{}"),
        ("packs/sample/models/char/char.moc3", ""),
        ("media/tiles/notes.txt", ""),
    ]);
    assert_eq!(
        errors(&assets),
        ["media/tiles/notes.txt: not an asset the game reads"]
    );
}

#[test]
fn the_assets_of_this_repository_are_right() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let reports = check(&Assets::open(&dir).unwrap()).unwrap_or_else(|errors| {
        let lines: Vec<String> = errors.iter().map(ToString::to_string).collect();
        panic!("{}", lines.join("\n"))
    });
    assert_eq!(reports[0].language, SOURCE_LANGUAGE);
}
