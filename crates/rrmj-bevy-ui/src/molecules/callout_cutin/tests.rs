use super::*;

#[test]
fn every_cutin_kind_has_distinct_animation_or_palette() {
    let kinds = [
        CutinKind::Chi,
        CutinKind::Pon,
        CutinKind::Kan,
        CutinKind::Riichi,
        CutinKind::Ron,
        CutinKind::Tsumo,
    ];
    for kind in kinds {
        assert!(!kind.asset_key().is_empty());
        assert!(kind.duration() >= 1.0);
        let mid = kind.frame_state(0.5, false);
        assert!(mid.banner_alpha > 0.9);
        assert!(mid.backdrop_alpha > 0.3);

        // Reduced motion disables camera shake, flash, and fast sweep.
        let calm = kind.frame_state(0.08, true);
        assert_eq!(calm.offset_x, 0.0);
        assert_eq!(calm.offset_y, 0.0);
        assert_eq!(calm.flash_alpha, 0.0);
        assert_eq!(calm.scale, 1.0);
    }

    // Verify distinct motion signatures early in the animation.
    let chi = CutinKind::Chi.frame_state(0.05, false);
    let riichi = CutinKind::Riichi.frame_state(0.05, false);
    let tsumo = CutinKind::Tsumo.frame_state(0.05, false);
    let ron = CutinKind::Ron.frame_state(0.02, false);
    assert!(chi.offset_x < -100.0);
    assert!(riichi.offset_x > 50.0);
    assert!(tsumo.offset_y > 20.0);
    assert!(ron.scale > 1.20 && ron.flash_alpha > 0.40);
}

#[test]
fn callout_cutin_spawns_top_layer_non_blocking_overlay() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    let theme = Theme::default();
    let props = CalloutCutinProps {
        kind: CutinKind::Ron,
        seat_name: "South (Right)".into(),
        phrase: "Ron!".into(),
        wordmark: None,
        character: None,
        progress: 0.4,
        reduced_motion: false,
    };

    let id = {
        let mut cmds = app.world_mut().commands();
        callout_cutin(&mut cmds, &theme, &props)
    };
    app.update();

    assert_eq!(app.world().get::<GlobalZIndex>(id).unwrap().0, 20);
    assert_eq!(*app.world().get::<Pickable>(id).unwrap(), Pickable::IGNORE);
}
