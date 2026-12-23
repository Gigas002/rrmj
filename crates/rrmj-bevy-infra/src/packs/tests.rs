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

#[test]
fn live2d_character_pack_validates_motions_phrases_and_refs() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("pack.toml"),
        r#"
name = "Live2D Pack"

[table]
host_character = "dealer"

[seats]
human_character = "dealer"
east_character = "dealer"

[characters.dealer]
kind = "live2d"
model = "models/dealer/dealer.model3.json"
scale = 1.25
offset_y = -0.1

[characters.dealer.motions]
idle = "models/dealer/idle.motion3.json"
pon = "models/dealer/pon.motion3.json"

[characters.dealer.expressions]
ron = "models/dealer/smile.exp3.json"

[characters.dealer.phrases]
pon = "Pon!!"
riichi = "Riichi!"
"#,
    )
    .unwrap();

    let pack = Pack::open(dir.path()).unwrap();
    assert_eq!(
        pack.manifest.table.host_character.as_deref(),
        Some("dealer")
    );
    assert_eq!(
        pack.manifest.seats.human_character.as_deref(),
        Some("dealer")
    );
    let spec = &pack.manifest.characters["dealer"];
    assert_eq!(spec.scale, Some(1.25));
    assert_eq!(spec.phrases["pon"], "Pon!!");
}

#[test]
fn unknown_character_reference_and_unsafe_motion_path_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("pack.toml"),
        "name = \"Bad Ref\"\n[seats]\neast_character = \"missing\"\n",
    )
    .unwrap();
    let err = Pack::open(dir.path()).unwrap_err();
    assert!(matches!(err, Error::InvalidPack { .. }));
    assert!(err.to_string().contains("missing"));

    let dir2 = tempfile::tempdir().unwrap();
    fs::write(
        dir2.path().join("pack.toml"),
        r#"
name = "Bad Motion"
[characters.a]
kind = "live2d"
model = "m.model3.json"
[characters.a.motions]
pon = "../../escape.motion3.json"
"#,
    )
    .unwrap();
    let err2 = Pack::open(dir2.path()).unwrap_err();
    assert!(matches!(err2, Error::UnsafePath { .. }));
}
