use super::*;

#[test]
fn valid_pack_parses_and_resolves_overrides() {
    let dir = tempfile::tempdir().unwrap();
    let pack_dir = dir.path().join("sakura");
    fs::create_dir_all(pack_dir.join("portraits")).unwrap();
    fs::write(pack_dir.join("portraits/host.png"), b"png").unwrap();
    fs::write(
        pack_dir.join("pack.toml"),
        r#"
name = "Sakura Parlour"
author = "Tester"
description = "Custom portraits"

[table]
host_portrait = "portraits/host.png"

[seats]
human = "portraits/host.png"

[characters.dealer]
portrait = "portraits/host.png"
kind = "live2d"
model = "rigs/dealer.model3.json"
"#,
    )
    .unwrap();

    let pack = load_pack("sakura", &[dir.path()]).unwrap();
    assert_eq!(pack.manifest.name, "Sakura Parlour");
    assert_eq!(
        pack.resolve_file("portraits/host.png"),
        Some(pack_dir.join("portraits/host.png"))
    );
    assert_eq!(
        pack.manifest.characters["dealer"].kind.as_deref(),
        Some("live2d")
    );
}

#[test]
fn path_traversal_in_manifest_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("pack.toml"),
        "name = \"Bad\"\n[seats]\nhuman = \"../outside.png\"\n",
    )
    .unwrap();
    let err = Pack::open(dir.path()).unwrap_err();
    assert!(matches!(err, Error::UnsafePath { .. }));
    assert!(err.to_string().contains("../outside.png"));
}

#[test]
fn unknown_field_in_manifest_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("pack.toml"),
        "name = \"Bad\"\nextra_key = 1\n",
    )
    .unwrap();
    let err = Pack::open(dir.path()).unwrap_err();
    assert!(matches!(err, Error::InvalidPack { .. }));
}

#[test]
fn discover_prefers_earlier_search_root() {
    let user_root = tempfile::tempdir().unwrap();
    let bundled_root = tempfile::tempdir().unwrap();
    fs::create_dir_all(user_root.path().join("demo")).unwrap();
    fs::create_dir_all(bundled_root.path().join("demo")).unwrap();
    fs::write(
        user_root.path().join("demo/pack.toml"),
        "name = \"User Demo\"\n",
    )
    .unwrap();
    fs::write(
        bundled_root.path().join("demo/pack.toml"),
        "name = \"Bundled Demo\"\n",
    )
    .unwrap();

    let packs = discover_packs(&[user_root.path(), bundled_root.path()]);
    assert_eq!(packs.len(), 1);
    assert_eq!(packs[0].name, "User Demo");
}
