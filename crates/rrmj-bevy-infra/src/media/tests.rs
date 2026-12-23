use std::path::Path;

use bevy::asset::Assets;
use bevy::image::Image;

use super::*;

#[test]
fn repository_media_loads_all_tiles_and_seat_emblems() {
    let assets_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let catalog = MediaCatalog::new(assets_dir, None);
    let mut images = Assets::<Image>::default();
    let media = TableMedia::load(&catalog, &mut images).unwrap();
    assert_eq!(media.tile_count(), TILE_IDS.len());
    assert!(media.tile("5mr").is_some());
    assert!(media.tile("rd").is_some());
    assert!(media.tile_back().is_some());
    for wind in WIND_KEYS {
        assert!(media.seat_portrait(wind, false).is_some());
    }
    for key in CALLOUT_KEYS {
        assert!(
            media.callout(key).is_some(),
            "missing shipped callout SVG: {key}"
        );
    }
}
