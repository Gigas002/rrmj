use super::*;

#[test]
fn active_seat_card_uses_gold_border_and_renders_badges() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    let theme = Theme::default();
    let props = SeatCardProps {
        name: "East (You)".into(),
        wind_short: "E".into(),
        score: "25,000".into(),
        portrait: None,
        dealer: true,
        riichi: true,
        furiten: true,
        active: true,
        dealer_label: "DEALER".into(),
        riichi_label: "RIICHI".into(),
        furiten_label: "FURITEN".into(),
    };
    let mut id = Entity::PLACEHOLDER;
    app.world_mut()
        .commands()
        .spawn(Node::default())
        .with_children(|p| {
            id = seat_card(p, &theme, &props);
        });
    app.update();
    assert_eq!(
        *app.world().get::<BorderColor>(id).unwrap(),
        BorderColor::all(GOLD)
    );
    let children = app.world().get::<Children>(id).unwrap();
    assert_eq!(children.len(), 2); // avatar slot + info column
}
