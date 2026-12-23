use super::*;

#[test]
fn character_stage_renders_portrait_info_and_optional_speech_bubble() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    let theme = Theme::default();
    let props = CharacterStageProps {
        name: "East (You)".into(),
        wind_short: "E".into(),
        score: "25,000".into(),
        portrait: None,
        stage_size: CHARACTER_STAGE,
        dealer: true,
        riichi: true,
        furiten: false,
        active: true,
        dealer_label: "DEALER".into(),
        riichi_label: "RIICHI".into(),
        furiten_label: "FURITEN".into(),
        speech: Some(("Pon!".into(), SpeechTone::Call)),
        layout: CharacterStageLayout::HorizontalLeft,
    };

    let mut id = Entity::PLACEHOLDER;
    app.world_mut()
        .commands()
        .spawn(Node::default())
        .with_children(|p| {
            id = character_stage(p, &theme, &props);
        });
    app.update();

    assert_eq!(
        *app.world().get::<BorderColor>(id).unwrap(),
        BorderColor::all(GOLD)
    );
    let children = app.world().get::<Children>(id).unwrap();
    assert_eq!(children.len(), 2); // framed portrait stage + info column

    let portrait_frame = children[0];
    let frame_children = app.world().get::<Children>(portrait_frame).unwrap();
    assert_eq!(frame_children.len(), 2); // fallback wind label + speech bubble overlay
}

#[test]
fn stacked_layout_uses_column_direction() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    let theme = Theme::default();
    let props = CharacterStageProps {
        name: "West".into(),
        wind_short: "W".into(),
        score: "25,000".into(),
        layout: CharacterStageLayout::Stacked,
        ..Default::default()
    };

    let mut id = Entity::PLACEHOLDER;
    app.world_mut()
        .commands()
        .spawn(Node::default())
        .with_children(|p| {
            id = character_stage(p, &theme, &props);
        });
    app.update();

    assert_eq!(
        app.world().get::<Node>(id).unwrap().flex_direction,
        FlexDirection::Column
    );
}
