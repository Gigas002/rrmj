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
