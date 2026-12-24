use super::*;

#[test]
fn meter_clamps_fill_percentage_to_unit_interval() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    let mut id = Entity::PLACEHOLDER;
    app.world_mut()
        .commands()
        .spawn(Node::default())
        .with_children(|p| {
            id = wall_meter(p, 240.0, 1.8);
        });
    app.update();
    let children = app.world().get::<Children>(id).unwrap();
    let fill_node = app.world().get::<Node>(children[0]).unwrap();
    assert_eq!(fill_node.width, percent(100.0));
}
