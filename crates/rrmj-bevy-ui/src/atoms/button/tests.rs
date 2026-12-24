use bevy::input_focus::FocusCause;

use super::*;

#[test]
fn focused_menu_button_highlights_border_and_reveals_marker() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, Controls));
    let theme = Theme::default();
    let mut btn_id = Entity::PLACEHOLDER;
    app.world_mut()
        .commands()
        .spawn(Node::default())
        .with_children(|parent| {
            btn_id = button(parent, &theme, "Start game", ButtonKind::Menu);
        });
    app.update();

    app.world_mut()
        .resource_mut::<InputFocus>()
        .set(btn_id, FocusCause::Navigated);
    app.update();

    let border = app.world().get::<BorderColor>(btn_id).unwrap();
    assert_eq!(*border, BorderColor::all(GOLD));
    let parts = app.world().get::<Parts>(btn_id).unwrap();
    assert_eq!(
        *app.world()
            .get::<Visibility>(parts.marker.unwrap())
            .unwrap(),
        Visibility::Inherited
    );
}

#[test]
fn disabled_button_uses_quiet_text_and_hides_focus_marker() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, Controls));
    let theme = Theme::default();
    let mut btn_id = Entity::PLACEHOLDER;
    app.world_mut()
        .commands()
        .spawn(Node::default())
        .with_children(|parent| {
            btn_id = button(parent, &theme, "Load game", ButtonKind::Menu);
        });
    app.update();

    app.world_mut()
        .entity_mut(btn_id)
        .insert(InteractionDisabled);
    app.world_mut()
        .resource_mut::<InputFocus>()
        .set(btn_id, FocusCause::Navigated);
    app.update();

    let parts = app.world().get::<Parts>(btn_id).unwrap();
    assert_eq!(app.world().get::<TextColor>(parts.label).unwrap().0, QUIET);
    assert_eq!(
        *app.world()
            .get::<Visibility>(parts.marker.unwrap())
            .unwrap(),
        Visibility::Hidden
    );
}
