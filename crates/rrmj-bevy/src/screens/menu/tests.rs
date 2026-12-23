use std::path::Path;

use bevy::asset::Assets;
use bevy::image::Image;
use rrmj_bevy_infra::media::TableMedia;

use super::*;

#[test]
fn opening_new_game_focuses_start_and_starting_transitions_to_table() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
        .init_state::<AppScreen>()
        .add_message::<AppExit>()
        .insert_resource(Settings {
            assets: Some(dir.clone()),
            ..Settings::default()
        })
        .insert_resource(MenuState {
            page: MenuPage::Home,
            setup: MatchSetup::new(
                rrmj_core::ai::Difficulty::Medium,
                0,
                rrmj_app::Timers::default(),
            ),
            saves: Vec::new(),
            packs: Vec::new(),
            selected: 0,
            notice: String::new(),
            preview_mode: true,
            assets_dir: dir,
            revision: 1,
        })
        .insert_resource(ActiveMatch::default())
        .insert_resource(TableMedia::default())
        .init_resource::<Assets<Image>>()
        .add_systems(
            Update,
            (
                |mut menu: ResMut<MenuState>,
                 mut settings: ResMut<Settings>,
                 mut active: ResMut<ActiveMatch>,
                 mut next: ResMut<NextState<AppScreen>>,
                 mut exit: MessageWriter<AppExit>,
                 mut media: ResMut<TableMedia>,
                 mut images: ResMut<Assets<Image>>| {
                    apply_action(
                        MenuAction::OpenNewGame,
                        &mut menu,
                        &mut settings,
                        &mut active,
                        &mut next,
                        &mut exit,
                        &mut media,
                        &mut images,
                    );
                    assert_eq!(menu.page, MenuPage::NewGame);
                    assert_eq!(menu.selected, 4);
                    apply_action(
                        MenuAction::StartMatch,
                        &mut menu,
                        &mut settings,
                        &mut active,
                        &mut next,
                        &mut exit,
                        &mut media,
                        &mut images,
                    );
                },
            ),
        );

    app.update();
    assert!(app.world().resource::<ActiveMatch>().session.is_some());
    app.update();
    assert_eq!(
        *app.world().resource::<State<AppScreen>>().get(),
        AppScreen::Table
    );
}
