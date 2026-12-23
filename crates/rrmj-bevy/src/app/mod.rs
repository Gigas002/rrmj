//! Application bootstrap: loads external assets, installs Fluent texts, resolves the
//! optional user asset pack, and launches the Bevy GUI.

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use rrmj_assets::Assets as GameAssets;
use rrmj_bevy_infra::catalog::MediaCatalog;
use rrmj_bevy_infra::live2d::Live2dStage;
use rrmj_bevy_infra::media::TableMedia;
use rrmj_bevy_infra::packs::{PackSummary, discover_packs, load_pack};
use rrmj_bevy_ui::atoms::button::Controls;
use rrmj_bevy_ui::tokens::metrics::{BASE_HEIGHT, BASE_WIDTH};
use rrmj_bevy_ui::tokens::palette::FELT;

use crate::error::AppError;
use crate::screens::menu::{MenuPlugin, MenuState};
use crate::screens::table::TablePlugin;
use crate::screens::{ActiveMatch, AppScreen};
use crate::settings::Settings;

/// Resolved asset directory and media catalog passed into Bevy `Startup`.
#[derive(Resource, Debug, Clone)]
pub struct AssetContext {
    /// Root `assets/` directory.
    pub assets_dir: PathBuf,
    /// Active media catalog (base + optional user pack).
    pub catalog: MediaCatalog,
    /// Discovered available packs across user and bundled pack folders.
    pub packs: Vec<PackSummary>,
}

/// Loads assets, installs Fluent texts, validates the configured asset pack, and launches
/// the Bevy window.
///
/// # Errors
///
/// [`AppError::NoAssets`], [`AppError::Assets`], [`AppError::Media`], or [`AppError::GuiExit`].
pub fn run(settings: Settings) -> Result<(), AppError> {
    let context = prepare(&settings)?;
    let title = format!("rrmj · {}", rrmj_core::VERSION);
    let menu = MenuState::from_settings(&settings, &context, false);
    launch(settings, context, menu, &title)
}

/// Launches a standalone preview using the repository's `assets/` folder with no user
/// config or saves touched.
///
/// # Errors
///
/// [`AppError::NoAssets`], [`AppError::Assets`], [`AppError::Media`], or [`AppError::GuiExit`].
pub fn run_preview() -> Result<(), AppError> {
    let repo_assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let settings = Settings {
        assets: Some(repo_assets),
        ..Settings::default()
    };
    let context = prepare(&settings)?;
    let menu = MenuState::from_settings(&settings, &context, true);
    launch(settings, context, menu, "rrmj · Parlour Preview")
}

/// Loads Fluent texts and constructs the [`AssetContext`] without starting a window
/// (also used by headless tests).
///
/// # Errors
///
/// [`AppError::NoAssets`], [`AppError::Assets`], or [`AppError::Media`].
pub fn prepare(settings: &Settings) -> Result<AssetContext, AppError> {
    let game_assets = match GameAssets::find(settings.assets.as_deref()) {
        Ok(assets) => assets,
        Err(rrmj_assets::Error::NotFound(path)) => return Err(AppError::NoAssets(path)),
        Err(err) => return Err(AppError::Assets(err)),
    };
    let texts = game_assets
        .texts(&settings.language)
        .map_err(AppError::Assets)?;
    rrmj_i18n::install(texts);

    let assets_dir = game_assets.dir().to_path_buf();
    let bundled_packs = assets_dir.join("packs");
    let roots = [settings.locations.packs.as_path(), bundled_packs.as_path()];
    let packs = discover_packs(&roots);
    let active_pack = match settings.pack.as_deref() {
        Some(spec) => Some(load_pack(spec, &roots)?),
        None => None,
    };
    let catalog = MediaCatalog::new(&assets_dir, active_pack);
    Ok(AssetContext {
        assets_dir,
        catalog,
        packs,
    })
}

fn launch(
    settings: Settings,
    context: AssetContext,
    menu: MenuState,
    title: &str,
) -> Result<(), AppError> {
    let mut app = App::new();
    app.insert_resource(ClearColor(FELT))
        .insert_resource(settings)
        .insert_resource(context)
        .insert_resource(menu)
        .insert_resource(ActiveMatch::default())
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: title.into(),
                resolution: (BASE_WIDTH as u32, BASE_HEIGHT as u32).into(),
                ..default()
            }),
            ..default()
        }))
        .init_state::<AppScreen>()
        .add_plugins((Controls, MenuPlugin, TablePlugin))
        .add_systems(Startup, setup_scene)
        .add_systems(Update, tick_live2d);

    if app.run().is_error() {
        return Err(AppError::GuiExit);
    }
    Ok(())
}

fn setup_scene(
    mut commands: Commands,
    context: Res<AssetContext>,
    mut images: ResMut<Assets<Image>>,
) {
    commands.spawn(Camera2d);
    match TableMedia::load(&context.catalog, &mut images) {
        Ok(media) => {
            commands.insert_resource(media);
        }
        Err(err) => {
            tracing::warn!("media load failed, using text fallbacks: {err}");
            commands.insert_resource(TableMedia::default());
        }
    }
    let (live2d, live2d_errors) = Live2dStage::load_from_catalog(&context.catalog, &mut images);
    for err in live2d_errors {
        tracing::warn!("Live2D model skipped: {err}");
    }
    commands.insert_resource(live2d);
}

fn tick_live2d(
    time: Res<Time<Real>>,
    screen: Res<State<AppScreen>>,
    settings: Res<Settings>,
    mut live2d: ResMut<Live2dStage>,
    mut images: ResMut<Assets<Image>>,
) {
    let on_menu = *screen.get() == AppScreen::Menu;
    let on_table = *screen.get() == AppScreen::Table;
    live2d.tick(
        time.delta_secs(),
        settings.reduced_motion,
        on_menu,
        on_table,
        &mut images,
    );
}
