use std::path::{Path, PathBuf};

use super::*;

#[test]
fn resolve_user_path_expands_tilde() {
    let home = Some(Path::new("/home/p"));
    assert_eq!(
        resolve_user_path("~/exports/save.rrmj.json", home),
        PathBuf::from("/home/p/exports/save.rrmj.json")
    );
    assert_eq!(resolve_user_path("~", home), PathBuf::from("/home/p"));
}

#[test]
fn resolve_user_path_keeps_other_paths() {
    let home = Some(Path::new("/home/p"));
    assert_eq!(
        resolve_user_path("/abs/x.json", home),
        PathBuf::from("/abs/x.json")
    );
    assert_eq!(resolve_user_path("rel/~x", home), PathBuf::from("rel/~x"));
    assert_eq!(
        resolve_user_path("~other/x", home),
        PathBuf::from("~other/x")
    );
    assert_eq!(
        resolve_user_path("~/x", None),
        PathBuf::from("~/x"),
        "no home: as typed"
    );
}

#[test]
fn the_bundled_scenarios_exist() {
    assert!(
        bundled_debug_scenarios_dir()
            .join("dealer_tsumo.json")
            .is_file()
    );
}
