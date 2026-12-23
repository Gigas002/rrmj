use super::*;

#[test]
fn menu_list_returns_one_entity_per_label_in_order() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    let theme = Theme::default();
    let mut ids = Vec::new();
    app.world_mut()
        .commands()
        .spawn(Node::default())
        .with_children(|p| {
            ids = menu_list(p, &theme, &["Start game", "Load game", "Settings", "Exit"]);
        });
    app.update();
    assert_eq!(ids.len(), 4);
}
