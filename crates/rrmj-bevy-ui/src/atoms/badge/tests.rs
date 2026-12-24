use super::*;

#[test]
fn riichi_and_furiten_badges_have_distinct_styles() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    let theme = Theme::default();
    let (mut riichi, mut furiten) = (Entity::PLACEHOLDER, Entity::PLACEHOLDER);
    app.world_mut()
        .commands()
        .spawn(Node::default())
        .with_children(|p| {
            riichi = badge(p, &theme, "RIICHI", BadgeTone::Riichi);
            furiten = badge(p, &theme, "FURITEN", BadgeTone::Furiten);
        });
    app.update();
    assert_eq!(
        app.world().get::<BackgroundColor>(riichi).unwrap().0,
        DANGER_BG
    );
    assert_eq!(
        app.world().get::<BackgroundColor>(furiten).unwrap().0,
        FURITEN_BG
    );
}
