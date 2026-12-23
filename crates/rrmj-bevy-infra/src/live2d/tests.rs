use std::fs;
use std::path::Path;

use mocari::assets::DecodedTexture;
use mocari::moc3::{Moc3DrawableMesh, Moc3DrawableVertex};

use super::*;
use crate::live2d::raster::{PortraitFrame, RasterScratch, rasterize_meshes};

fn solid_texture(rgba: [u8; 4]) -> DecodedTexture {
    let mut bytes = Vec::with_capacity(4 * 4 * 4);
    for _ in 0..16 {
        bytes.extend_from_slice(&rgba);
    }
    DecodedTexture::new(4, 4, bytes)
}

fn quad_mesh(
    rect: [f32; 4],
    tex_idx: i32,
    flags: u8,
    opacity: f32,
    draw_order: f32,
    masks: Vec<i32>,
) -> Moc3DrawableMesh {
    let [x0, y0, x1, y1] = rect;
    let verts = vec![
        Moc3DrawableVertex::new([x0, y0], [0.0, 1.0]),
        Moc3DrawableVertex::new([x1, y0], [1.0, 1.0]),
        Moc3DrawableVertex::new([x1, y1], [1.0, 0.0]),
        Moc3DrawableVertex::new([x0, y1], [0.0, 0.0]),
    ];
    Moc3DrawableMesh::from_parts(
        tex_idx,
        flags,
        opacity,
        draw_order,
        verts,
        vec![0, 1, 2, 0, 2, 3],
        masks,
    )
}

#[test]
fn reaction_kind_keys_and_durations_are_consistent() {
    assert_eq!(ReactionKind::Idle.key(), "idle");
    assert_eq!(ReactionKind::Idle.duration(), 0.0);
    for kind in [
        ReactionKind::Pon,
        ReactionKind::Chi,
        ReactionKind::Kan,
        ReactionKind::Riichi,
        ReactionKind::Ron,
        ReactionKind::Tsumo,
        ReactionKind::Draw,
        ReactionKind::Discard,
    ] {
        assert!(!kind.key().is_empty());
        assert!(kind.duration() > 0.0);
    }
}

#[test]
fn bounded_loader_rejects_model_escaping_root() {
    let dir = tempfile::tempdir().unwrap();
    let sub = dir.path().join("model");
    fs::create_dir_all(&sub).unwrap();
    fs::write(dir.path().join("secret.moc3"), b"not-a-moc3").unwrap();
    let model_json = sub.join("bad.model3.json");
    fs::write(
        &model_json,
        r#"{
            "Version": 3,
            "FileReferences": {
                "Moc": "../secret.moc3",
                "Textures": []
            }
        }"#,
    )
    .unwrap();

    let err = load_bounded_runtime(&model_json).unwrap_err();
    assert!(matches!(err, Error::InvalidLive2d { .. }));
    assert!(err.to_string().contains("escapes model root"));
}

#[test]
fn rasterizer_blends_and_clips_synthetic_meshes() {
    let width = 16u32;
    let height = 16u32;
    let textures = vec![
        solid_texture([255, 0, 0, 255]),     // 0: red
        solid_texture([0, 0, 255, 255]),     // 1: blue
        solid_texture([255, 255, 255, 255]), // 2: white mask
    ];

    // Mesh 0: mask covering only the right half [0..1] × [-1..1] (invisible itself via opacity 0)
    let mask_mesh = quad_mesh([0.0, -1.0, 1.0, 1.0], 2, 0, 0.0, 0.0, Vec::new());
    // Mesh 1: red background covering full [-1..1]
    let bg_mesh = quad_mesh([-1.0, -1.0, 1.0, 1.0], 0, 0, 1.0, 1.0, Vec::new());
    // Mesh 2: blue foreground clipped by mesh 0 (so only right half turns blue!)
    let fg_mesh = quad_mesh([-1.0, -1.0, 1.0, 1.0], 1, 0, 1.0, 2.0, vec![0]);

    let meshes = vec![mask_mesh, bg_mesh, fg_mesh];
    let frame = PortraitFrame {
        reverse_y: false,
        center_x: 0.0,
        top_y: 1.0,
        pixels_per_unit: height as f32 * 0.5,
        half_width: width as f32 * 0.5,
    };

    let mut scratch = RasterScratch::default();
    let mut out = vec![0u8; (width * height * 4) as usize];
    rasterize_meshes(
        &meshes,
        &textures,
        frame,
        width,
        height,
        &mut scratch,
        &mut out,
    );

    // Left half pixel (x=3, y=8) must be red (unclipped by blue)
    let left_idx = (8 * width as usize + 3) * 4;
    assert_eq!(&out[left_idx..left_idx + 4], &[255, 0, 0, 255]);

    // Right half pixel (x=12, y=8) must be blue (inside mask)
    let right_idx = (8 * width as usize + 12) * 4;
    assert_eq!(&out[right_idx..right_idx + 4], &[0, 0, 255, 255]);
}

#[test]
fn rasterizer_supports_inverted_masks_and_additive_blend() {
    let width = 16u32;
    let height = 16u32;
    let textures = vec![
        solid_texture([100, 0, 0, 255]),
        solid_texture([0, 120, 0, 255]),
        solid_texture([255, 255, 255, 255]),
    ];

    // Mask on right half [0..1]
    let mask_mesh = quad_mesh([0.0, -1.0, 1.0, 1.0], 2, 0, 0.0, 0.0, Vec::new());
    // Red base everywhere
    let bg_mesh = quad_mesh([-1.0, -1.0, 1.0, 1.0], 0, 0, 1.0, 1.0, Vec::new());
    // Additive green with inverted mask (flags: bit 0 = Additive, bit 3 = InvertedMask)
    let fg_mesh = quad_mesh(
        [-1.0, -1.0, 1.0, 1.0],
        1,
        (1 << 0) | (1 << 3),
        1.0,
        2.0,
        vec![0],
    );

    let meshes = vec![mask_mesh, bg_mesh, fg_mesh];
    let frame = PortraitFrame {
        reverse_y: false,
        center_x: 0.0,
        top_y: 1.0,
        pixels_per_unit: height as f32 * 0.5,
        half_width: width as f32 * 0.5,
    };

    let mut scratch = RasterScratch::default();
    let mut out = vec![0u8; (width * height * 4) as usize];
    rasterize_meshes(
        &meshes,
        &textures,
        frame,
        width,
        height,
        &mut scratch,
        &mut out,
    );

    // Left half (outside mask, inverted -> active) gets red + green additive
    let left_idx = (8 * width as usize + 3) * 4;
    assert_eq!(&out[left_idx..left_idx + 4], &[100, 120, 0, 255]);

    // Right half (inside mask, inverted -> masked out) stays pure red
    let right_idx = (8 * width as usize + 12) * 4;
    assert_eq!(&out[right_idx..right_idx + 4], &[100, 0, 0, 255]);
}

#[test]
fn empty_catalog_produces_empty_live2d_stage() {
    let dir = tempfile::tempdir().unwrap();
    let catalog = MediaCatalog::new(dir.path(), None);
    let mut images = Assets::<Image>::default();
    let (stage, errors) = Live2dStage::load_from_catalog(&catalog, &mut images);
    assert!(errors.is_empty());
    assert!(stage.host_image().is_none());
    assert_eq!(stage.loaded_seat_count(), 0);
}

#[test]
fn stage_skips_missing_optional_model_gracefully() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("pack.toml"),
        r#"
name = "Broken Rig Pack"
[table]
host_character = "ghost"
[characters.ghost]
kind = "live2d"
model = "models/missing.model3.json"
"#,
    )
    .unwrap();
    let pack = crate::Pack::open(dir.path()).unwrap();
    let catalog = MediaCatalog::new(dir.path(), Some(pack));
    let mut images = Assets::<Image>::default();
    let (stage, errors) = Live2dStage::load_from_catalog(&catalog, &mut images);
    assert!(errors.is_empty());
    assert!(stage.host_image().is_none());
}

#[test]
fn optional_local_hiyori_pack_renders_and_animates() {
    // Runs only when a local Cubism test pack is explicitly supplied via env var
    // (keeps unit tests isolated and deterministic in CI).
    let Ok(pack_path) = std::env::var("RRMJ_TEST_LIVE2D_PACK") else {
        return;
    };
    let pack = crate::Pack::open(Path::new(&pack_path)).expect("open test live2d pack");
    let catalog = MediaCatalog::new(Path::new(&pack_path), Some(pack));
    let mut images = Assets::<Image>::default();
    let (mut stage, errors) = Live2dStage::load_from_catalog(&catalog, &mut images);
    assert!(errors.is_empty(), "unexpected Live2D errors: {errors:?}");
    assert!(stage.host_image().is_some());
    assert_eq!(stage.loaded_seat_count(), 4);
    assert_eq!(stage.seat_phrase(0, ReactionKind::Pon), Some("Pon!"));

    stage.trigger_seat(0, ReactionKind::Pon);
    stage.tick(0.08, false, true, true, &mut images);

    let seat0_handle = stage.seat_image(0).unwrap();
    let img = images.get(&seat0_handle).unwrap();
    let data = img.data.as_ref().unwrap();
    let non_transparent = data
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|px| px[3] > 16)
        .count();
    assert!(
        non_transparent > 1500,
        "expected visible rendered Live2D character pixels, got {non_transparent}"
    );
    if let Ok(out_raw) = std::env::var("RRMJ_TEST_LIVE2D_OUT") {
        let _ = fs::write(out_raw, data);
    }
}

#[test]
fn idle_gaze_sequence_varies_deterministically() {
    let g0 = next_idle_gaze(0);
    let g1 = next_idle_gaze(1);
    let g2 = next_idle_gaze(2);
    assert_ne!(g0, g1);
    assert_ne!(g1, g2);
    assert_eq!(g0, next_idle_gaze(0));
    assert!(g0.2 >= 2.4 && g0.2 <= 5.0);
}
