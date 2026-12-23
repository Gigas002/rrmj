use std::path::Path;

use bevy::asset::Assets;
use bevy::image::Image;
use rrmj_bevy_infra::catalog::MediaCatalog;
use rrmj_bevy_infra::live2d::Live2dStage;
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
        .insert_resource(AssetContext {
            assets_dir: dir.clone(),
            catalog: MediaCatalog::new(&dir, None),
            packs: Vec::new(),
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
        .insert_resource(Live2dStage::default())
        .insert_resource(Theme::default())
        .init_resource::<Assets<Image>>()
        .init_resource::<Assets<Font>>()
        .add_systems(
            Update,
            (
                |mut menu: ResMut<MenuState>,
                 mut settings: ResMut<Settings>,
                 mut context: ResMut<AssetContext>,
                 mut active: ResMut<ActiveMatch>,
                 mut next: ResMut<NextState<AppScreen>>,
                 mut exit: MessageWriter<AppExit>,
                 mut media: ResMut<TableMedia>,
                 mut live2d: ResMut<Live2dStage>,
                 mut theme: ResMut<Theme>,
                 mut images: ResMut<Assets<Image>>,
                 mut fonts: ResMut<Assets<Font>>| {
                    apply_action(
                        MenuAction::OpenNewGame,
                        &mut menu,
                        &mut settings,
                        &mut context,
                        &mut active,
                        &mut next,
                        &mut exit,
                        &mut media,
                        &mut live2d,
                        &mut theme,
                        &mut images,
                        &mut fonts,
                    );
                    assert_eq!(menu.page, MenuPage::NewGame);
                    assert_eq!(menu.selected, 4);
                    apply_action(
                        MenuAction::StartMatch,
                        &mut menu,
                        &mut settings,
                        &mut context,
                        &mut active,
                        &mut next,
                        &mut exit,
                        &mut media,
                        &mut live2d,
                        &mut theme,
                        &mut images,
                        &mut fonts,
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
