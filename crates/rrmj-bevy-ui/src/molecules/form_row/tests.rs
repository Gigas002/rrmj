use super::*;

#[test]
fn editable_row_is_interactive_and_read_only_row_is_not() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    let theme = Theme::default();
    let (mut ro, mut ed) = (Entity::PLACEHOLDER, Entity::PLACEHOLDER);
    app.world_mut()
        .commands()
        .spawn(Node::default())
        .with_children(|p| {
            ro = form_row(p, &theme, "East", "Human", false, false);
            ed = form_row(p, &theme, "Turn timer", "30 s", true, true);
        });
    app.update();
    assert!(app.world().get::<Button>(ro).is_none());
    assert!(app.world().get::<Button>(ed).is_some());
    assert_eq!(
        *app.world().get::<BorderColor>(ed).unwrap(),
        BorderColor::all(GOLD)
    );
}
