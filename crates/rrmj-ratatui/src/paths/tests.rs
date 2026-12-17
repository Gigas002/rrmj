use std::path::PathBuf;

use super::*;

#[test]
fn resolve_user_path_expands_tilde() {
    let home = std::env::var_os("HOME").expect("HOME");
    let path = resolve_user_path("~/exports/save.rrmj.json");
    assert_eq!(path, PathBuf::from(home).join("exports/save.rrmj.json"));
}

#[test]
fn resolve_user_path_keeps_other_paths() {
    assert_eq!(
        resolve_user_path("/abs/x.json"),
        PathBuf::from("/abs/x.json")
    );
    assert_eq!(resolve_user_path("rel/~x"), PathBuf::from("rel/~x"));
}

#[test]
fn the_bundled_scenarios_exist() {
    assert!(
        bundled_debug_scenarios_dir()
            .join("dealer_tsumo.json")
            .is_file()
    );
}
