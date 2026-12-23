use super::*;
use crate::tokens::metrics::TILE_HAND;

#[test]
fn selected_tile_lifts_upward_and_uses_gold_border() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    let theme = Theme::default();
    let mut id = Entity::PLACEHOLDER;
    app.world_mut()
        .commands()
        .spawn(Node::default())
        .with_children(|p| {
            id = tile_card(
                p,
                &theme,
                None,
                "5mr",
                TILE_HAND,
                TileState {
                    selected: true,
                    red: true,
                    drawn_gap: true,
                    interactive: true,
                    ..TileState::default()
                },
            );
        });
    app.update();

    let node = app.world().get::<Node>(id).unwrap();
    assert_eq!(node.margin.bottom, px(12.0));
    assert_eq!(node.margin.left, px(14.0));
    assert_eq!(
        *app.world().get::<BorderColor>(id).unwrap(),
        BorderColor::all(GOLD)
    );
    assert!(app.world().get::<Button>(id).is_some());
}
