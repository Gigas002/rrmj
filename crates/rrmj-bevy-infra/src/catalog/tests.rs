use std::fs;

use super::*;

#[test]
fn pack_tile_and_seat_override_base_assets() {
    let base = tempfile::tempdir().unwrap();
    fs::create_dir_all(base.path().join("media/tiles")).unwrap();
    fs::create_dir_all(base.path().join("media/seats")).unwrap();
    fs::write(base.path().join("media/tiles/1m.svg"), "<svg/>").unwrap();
    fs::write(base.path().join("media/tiles/2m.svg"), "<svg/>").unwrap();
    fs::write(base.path().join("media/seats/east.svg"), "<svg/>").unwrap();

    let pack_dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(pack_dir.path().join("tiles")).unwrap();
    fs::create_dir_all(pack_dir.path().join("portraits")).unwrap();
    fs::write(pack_dir.path().join("tiles/1m.png"), "png").unwrap();
    fs::write(pack_dir.path().join("portraits/me.png"), "png").unwrap();
    fs::write(
        pack_dir.path().join("pack.toml"),
        "name = \"Custom\"\n[seats]\nhuman = \"portraits/me.png\"\n",
    )
    .unwrap();
    let pack = Pack::open(pack_dir.path()).unwrap();

    let catalog = MediaCatalog::new(base.path(), Some(pack));
    assert_eq!(
        catalog.tile_path("1m"),
        Some(pack_dir.path().join("tiles/1m.png"))
    );
    assert_eq!(
        catalog.tile_path("2m"),
        Some(base.path().join("media/tiles/2m.svg"))
    );
    assert_eq!(
        catalog.seat_portrait_path("east", true),
        Some(pack_dir.path().join("portraits/me.png"))
    );
    assert_eq!(
        catalog.seat_portrait_path("east", false),
        Some(base.path().join("media/seats/east.svg"))
    );
}

#[test]
fn catalog_resolves_live2d_character_bindings() {
    let base = tempfile::tempdir().unwrap();
    let pack_dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(pack_dir.path().join("models/hero/motions")).unwrap();
    fs::write(pack_dir.path().join("models/hero/hero.model3.json"), "{}").unwrap();
    fs::write(
        pack_dir.path().join("models/hero/motions/pon.motion3.json"),
        "{}",
    )
    .unwrap();
    fs::write(
        pack_dir.path().join("pack.toml"),
        r#"
name = "Hero Pack"

[table]
host_character = "hero"

[seats]
human_character = "hero"
south_character = "hero"

[characters.hero]
kind = "live2d"
model = "models/hero/hero.model3.json"
scale = 1.15

[characters.hero.motions]
pon = "models/hero/motions/pon.motion3.json"

[characters.hero.phrases]
pon = "Pon!"
"#,
    )
    .unwrap();

    let pack = Pack::open(pack_dir.path()).unwrap();
    let catalog = MediaCatalog::new(base.path(), Some(pack));

    let host = catalog.host_character().expect("host live2d binding");
    assert_eq!(host.id, "hero");
    assert_eq!(host.scale, 1.15);
    assert_eq!(
        host.motions.get("pon"),
        Some(&pack_dir.path().join("models/hero/motions/pon.motion3.json"))
    );
    assert_eq!(host.phrases.get("pon").map(String::as_str), Some("Pon!"));

    assert!(catalog.seat_character("east", true).is_some());
    assert!(catalog.seat_character("south", false).is_some());
    assert!(catalog.seat_character("west", false).is_none());
}
