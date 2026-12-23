use super::*;

#[test]
fn speech_bubble_uses_tone_palette_and_displays_phrase() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    let theme = Theme::default();
    let mut call_id = Entity::PLACEHOLDER;
    let mut riichi_id = Entity::PLACEHOLDER;
    let mut win_id = Entity::PLACEHOLDER;
    app.world_mut()
        .commands()
        .spawn(Node::default())
        .with_children(|p| {
            call_id = speech_bubble(p, &theme, "Pon!", SpeechTone::Call);
            riichi_id = speech_bubble(p, &theme, "Riichi!", SpeechTone::Riichi);
            win_id = speech_bubble(p, &theme, "Ron!", SpeechTone::Win);
        });
    app.update();

    assert_eq!(
        *app.world().get::<BackgroundColor>(call_id).unwrap(),
        BackgroundColor(CALL_BG)
    );
    assert_eq!(
        *app.world().get::<BorderColor>(riichi_id).unwrap(),
        BorderColor::all(VERMILION)
    );
    assert_eq!(
        *app.world().get::<BorderColor>(win_id).unwrap(),
        BorderColor::all(GOLD)
    );

    let child = app.world().get::<Children>(call_id).unwrap()[0];
    assert_eq!(app.world().get::<Text>(child).unwrap().0, "Pon!");
}
