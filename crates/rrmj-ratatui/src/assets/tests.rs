use std::path::PathBuf;

use super::*;

fn settings(language: &str) -> Settings {
    Settings {
        assets: Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets")),
        language: language.into(),
        ..Settings::default()
    }
}

#[test]
fn the_texts_and_the_cheatsheet_of_the_language() {
    let (texts, cheatsheet) = read(&settings("en")).unwrap();
    assert_eq!(texts.language(), "en");
    assert!(!cheatsheet.sections.is_empty());
}

#[test]
fn a_language_that_is_not_there_is_the_configs_error_if_there_is_one() {
    let err = read(&settings("xx")).unwrap_err();
    assert!(matches!(err, AppError::Assets(Error::NoLanguage { .. })));
    let settings = Settings {
        config_path: Some("config.toml".into()),
        ..settings("xx")
    };
    let err = read(&settings).unwrap_err().to_string();
    assert!(
        err.starts_with("config.toml: language: no language `xx`"),
        "{err}"
    );
}
