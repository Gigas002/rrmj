use std::path::Path;

use super::*;

#[test]
fn valid_svg_rasterizes_to_expected_dimensions_and_visible_pixels() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 140">
        <rect x="0" y="0" width="100" height="140" fill="#F6F1E3"/>
        <circle cx="50" cy="70" r="24" fill="#D94436"/>
    </svg>"##;
    let image = rasterize_svg(svg, Path::new("sample.svg"), 100, 140).unwrap();
    assert_eq!(image.width(), 100);
    assert_eq!(image.height(), 140);
    let data = image.data.as_deref().unwrap();
    assert_eq!(data.len(), 100 * 140 * 4);
    // Center pixel should be vermilion (#D94436).
    let center = (70 * 100 + 50) * 4;
    assert_eq!(data[center], 0xD9);
    assert_eq!(data[center + 1], 0x44);
    assert_eq!(data[center + 2], 0x36);
    assert_eq!(data[center + 3], 0xFF);
}

#[test]
fn invalid_svg_names_its_path() {
    let err = rasterize_svg(b"<not-svg", Path::new("broken/tile.svg"), 64, 64).unwrap_err();
    assert!(matches!(err, Error::InvalidSvg { .. }));
    assert!(err.to_string().contains("broken/tile.svg"));
}

#[test]
fn shipped_tile_svgs_all_rasterize_cleanly() {
    let tiles_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/media/tiles");
    for id in crate::TILE_IDS {
        let path = tiles_dir.join(format!("{id}.svg"));
        let image = load_image_file(&path, 100, 140)
            .unwrap_or_else(|e| panic!("failed to load {}: {e}", path.display()));
        assert_eq!((image.width(), image.height()), (100, 140));
    }
    let back = load_image_file(&tiles_dir.join("back.svg"), 100, 140).unwrap();
    assert_eq!((back.width(), back.height()), (100, 140));
}

#[test]
fn unsupported_extension_returns_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("readme.txt");
    fs::write(&path, "hello").unwrap();
    let err = load_image_file(&path, 32, 32).unwrap_err();
    assert!(matches!(err, Error::InvalidImage { .. }));
    assert!(err.to_string().contains("readme.txt"));
}
