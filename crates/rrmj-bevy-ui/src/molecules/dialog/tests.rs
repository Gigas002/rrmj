use super::*;

#[test]
fn dialog_spawns_backdrop_and_panel_with_children() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    let theme = Theme::default();
    let mut id = Entity::PLACEHOLDER;
    app.world_mut()
        .commands()
        .spawn(Node::default())
        .with_children(|p| {
            id = dialog(p, &theme, "Pause", 480.0, false, |body| {
                body.spawn(label(&theme, Role::Body, "Game paused", IVORY));
            });
        });
    app.update();
    let children = app.world().get::<Children>(id).unwrap();
    assert_eq!(children.len(), 1);
    let panel_children = app.world().get::<Children>(children[0]).unwrap();
    assert_eq!(panel_children.len(), 3); // heading, divider, body text
}
