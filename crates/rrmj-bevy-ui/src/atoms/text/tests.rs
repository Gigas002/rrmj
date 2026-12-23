use super::*;
use crate::tokens::palette::IVORY;

#[test]
fn label_spawns_text_with_color() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    let theme = Theme::default();
    let entity = app
        .world_mut()
        .spawn(label(&theme, Role::Body, "East 1", IVORY))
        .id();
    let text = app.world().get::<Text>(entity).unwrap();
    assert_eq!(text.0, "East 1");
    assert_eq!(app.world().get::<TextColor>(entity).unwrap().0, IVORY);
}
