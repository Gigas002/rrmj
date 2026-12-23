use std::path::Path;

use super::*;

#[test]
fn prepare_loads_repository_assets_and_catalog() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let settings = Settings {
        assets: Some(dir.clone()),
        ..Settings::default()
    };
    let ctx = prepare(&settings).unwrap();
    assert_eq!(ctx.assets_dir, dir);
    assert!(ctx.catalog.tile_path("1m").is_some());
    assert!(ctx.catalog.tile_path("back").is_some());
    assert!(ctx.catalog.seat_portrait_path("east", false).is_some());
}

#[test]
fn prepare_errors_on_missing_pack() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let settings = Settings {
        assets: Some(dir),
        pack: Some("nonexistent-pack-xyz".into()),
        ..Settings::default()
    };
    let err = prepare(&settings).unwrap_err();
    assert_eq!(err.exit_code(), 2);
    assert!(err.to_string().contains("nonexistent-pack-xyz"));
}
