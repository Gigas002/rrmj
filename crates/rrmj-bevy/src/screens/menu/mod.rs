//! Main Menu, New Game setup, Load Save picker, and Settings screen:
//!
//! - `mod.rs`: state (`MenuState`), Bevy `MenuPlugin`, keyboard navigation, and click actions.
//! - `view_model/`: pure `build` from state + settings to plain [`view_model::MenuVm`].
//! - `view/`: spawns Traditional Riichi Parlour screens from `rrmj-bevy-ui`.

pub mod view;
pub mod view_model;

#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use rrmj_app::prefs::{cycle_cpu, cycle_difficulty, cycle_response, cycle_turn};
use rrmj_app::recordings::Library;
use rrmj_app::{Match, MatchSetup, RecordingEntry, ResumeSetup};
use rrmj_bevy_infra::catalog::MediaCatalog;
use rrmj_bevy_infra::live2d::Live2dStage;
use rrmj_bevy_infra::media::TableMedia;
use rrmj_bevy_infra::packs::{PackSummary, load_pack};
use rrmj_bevy_ui::tokens::metrics::{BASE_HEIGHT, BASE_WIDTH};
use rrmj_bevy_ui::tokens::typography::Theme;
use rrmj_core::replay::GameStatus;
use rrmj_i18n::t;

use crate::app::{AssetContext, load_pack_theme};
use crate::screens::{ActiveMatch, AppScreen};
use crate::settings::Settings;

/// Which menu view or modal dialog is open.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum MenuPage {
    /// Parlour landing screen with showcase card.
    #[default]
    Home,
    /// Seat, CPU difficulty, and timer configuration before dealing.
    NewGame,
    /// In-progress saves list (shared with `rrmj-ratatui`).
    Saves,
    /// Shared config (`config.toml`) and GUI preferences (`bevy.toml`, pack picker).
    Settings,
}

/// Mutable state of the Menu screen.
#[derive(Resource)]
pub struct MenuState {
    /// Currently open page or dialog.
    pub page: MenuPage,
    /// Draft match setup for the New Game dialog.
    pub setup: MatchSetup,
    /// Available in-progress saves from the shared recordings library.
    pub saves: Vec<RecordingEntry>,
    /// Discovered user/bundled asset packs.
    pub packs: Vec<PackSummary>,
    /// Focused control index within the current page.
    pub selected: usize,
    /// Feedback or error line shown on the menu.
    pub notice: String,
    /// Whether launched in standalone preview mode (no saves/config writes).
    pub preview_mode: bool,
    /// Root `assets/` directory for live pack reloads.
    pub assets_dir: PathBuf,
    /// Monotonic revision bumped whenever the menu UI must be rebuilt.
    pub revision: u64,
}

impl MenuState {
    /// Builds initial menu state from resolved `settings` and `context`.
    pub fn from_settings(settings: &Settings, context: &AssetContext, preview_mode: bool) -> Self {
        let saves = if preview_mode {
            Vec::new()
        } else {
            load_saves(settings)
        };
        Self {
            page: MenuPage::Home,
            setup: MatchSetup::new(
                settings.default_difficulty,
                settings.human_seat,
                settings.timers(),
            ),
            saves,
            packs: context.packs.clone(),
            selected: 0,
            notice: String::new(),
            preview_mode,
            assets_dir: context.assets_dir.clone(),
            revision: 1,
        }
    }

    /// Bumps revision so [`view::sync`] redraws the menu tree.
    pub fn dirty(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    /// Refreshes the in-progress saves list from disk.
    pub fn refresh_saves(&mut self, settings: &Settings) {
        if !self.preview_mode {
            self.saves = load_saves(settings);
        }
    }

    /// Switches to `page` and focuses `focus_index`.
    pub fn open_page(&mut self, page: MenuPage, focus_index: usize) {
        self.page = page;
        self.selected = focus_index;
        self.notice.clear();
        self.dirty();
    }
}

fn load_saves(settings: &Settings) -> Vec<RecordingEntry> {
    let lib = Library::new(settings.resolved_recordings_dir());
    lib.list(GameStatus::InProgress).unwrap_or_default()
}

/// Click / keyboard action bound to each menu button.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    /// Open the New Game setup dialog.
    OpenNewGame,
    /// Open the Load Save dialog.
    OpenSaves,
    /// Open the Settings dialog.
    OpenSettings,
    /// Quit the application.
    Quit,
    /// Return from a dialog to the Main Menu.
    Back,
    /// Cycle the human seat in New Game setup.
    SetupSeat,
    /// Cycle CPU difficulty for one seat in New Game setup.
    SetupDifficulty(usize),
    /// Cycle CPU decision delay in New Game setup.
    SetupCpuDelay,
    /// Cycle turn timer in New Game setup.
    SetupTurnTimer,
    /// Cycle call response timer in New Game setup.
    SetupResponseTimer,
    /// Deal and enter the playable table.
    StartMatch,
    /// Load the save at `index` and enter the playable table.
    LoadSave(usize),
    /// Cycle preferred default CPU difficulty in Settings.
    SettingDifficulty,
    /// Cycle preferred human seat in Settings.
    SettingSeat,
    /// Cycle default CPU delay in Settings.
    SettingCpuDelay,
    /// Cycle default turn timer in Settings.
    SettingTurnTimer,
    /// Cycle default response timer in Settings.
    SettingResponseTimer,
    /// Cycle active user asset pack in Settings.
    SettingPack,
    /// Toggle reduced motion in Settings.
    SettingReducedMotion,
}

/// Ordered focus targets currently on screen.
#[derive(Resource, Default)]
pub struct MenuTargets(pub Vec<Entity>);

/// Marker on the Menu screen's root UI entity so it despawns cleanly on `OnExit(Menu)`.
#[derive(Component)]
pub struct MenuRoot;

/// Registers the Menu screen systems and observers.
pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MenuTargets>()
            .add_systems(OnEnter(AppScreen::Menu), enter_menu)
            .add_systems(OnExit(AppScreen::Menu), despawn_menu)
            .add_systems(
                Update,
                (
                    update_ui_scale,
                    keyboard.run_if(in_state(AppScreen::Menu)),
                    view::sync.run_if(in_state(AppScreen::Menu)),
                )
                    .chain(),
            )
            .add_observer(on_activate);
    }
}

fn enter_menu(mut menu: ResMut<MenuState>, settings: Res<Settings>) {
    menu.refresh_saves(&settings);
    menu.setup = MatchSetup::new(
        settings.default_difficulty,
        settings.human_seat,
        settings.timers(),
    );
    menu.open_page(MenuPage::Home, 0);
}

fn despawn_menu(
    mut commands: Commands,
    roots: Query<Entity, With<MenuRoot>>,
    mut targets: ResMut<MenuTargets>,
) {
    for entity in &roots {
        commands.entity(entity).despawn();
    }
    targets.0.clear();
}

fn update_ui_scale(windows: Query<&Window>, mut scale: ResMut<UiScale>) {
    let Some(window) = windows.iter().next() else {
        return;
    };
    let factor = (window.width() / BASE_WIDTH).min(window.height() / BASE_HEIGHT);
    if factor > 0.0 && (scale.0 - factor).abs() > 0.001 {
        scale.0 = factor;
    }
}

#[allow(clippy::too_many_arguments)]
fn keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    mut menu: ResMut<MenuState>,
    mut settings: ResMut<Settings>,
    mut context: ResMut<AssetContext>,
    targets: Res<MenuTargets>,
    actions: Query<&MenuAction>,
    mut focus: ResMut<InputFocus>,
    mut active_match: ResMut<ActiveMatch>,
    mut next_screen: ResMut<NextState<AppScreen>>,
    mut exit: MessageWriter<AppExit>,
    mut media: ResMut<TableMedia>,
    mut live2d: ResMut<Live2dStage>,
    mut theme: ResMut<Theme>,
    mut images: ResMut<Assets<Image>>,
    mut fonts: ResMut<Assets<Font>>,
) {
    if keys.just_pressed(KeyCode::Escape) && menu.page != MenuPage::Home {
        apply_action(
            MenuAction::Back,
            &mut menu,
            &mut settings,
            &mut context,
            &mut active_match,
            &mut next_screen,
            &mut exit,
            &mut media,
            &mut live2d,
            &mut theme,
            &mut images,
            &mut fonts,
        );
        return;
    }

    if !targets.0.is_empty() {
        let tab = keys.just_pressed(KeyCode::Tab);
        let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
        let prev = keys.just_pressed(KeyCode::ArrowUp) || (tab && shift);
        let next = keys.just_pressed(KeyCode::ArrowDown) || (tab && !shift);
        if prev || next {
            let n = targets.0.len();
            let cur = targets
                .0
                .iter()
                .position(|id| Some(*id) == focus.get())
                .unwrap_or(menu.selected.min(n - 1));
            let next_idx = if prev {
                (cur + n - 1) % n
            } else {
                (cur + 1) % n
            };
            menu.selected = next_idx;
            focus.set(targets.0[next_idx], FocusCause::Navigated);
            return;
        }
    }

    if keys.any_just_pressed([
        KeyCode::Enter,
        KeyCode::Space,
        KeyCode::ArrowLeft,
        KeyCode::ArrowRight,
    ]) && let Some(focused) = focus.get()
        && let Ok(&action) = actions.get(focused)
    {
        let side_key = keys.any_just_pressed([KeyCode::ArrowLeft, KeyCode::ArrowRight]);
        let is_cycler = matches!(
            action,
            MenuAction::SetupSeat
                | MenuAction::SetupDifficulty(_)
                | MenuAction::SetupCpuDelay
                | MenuAction::SetupTurnTimer
                | MenuAction::SetupResponseTimer
                | MenuAction::SettingDifficulty
                | MenuAction::SettingSeat
                | MenuAction::SettingCpuDelay
                | MenuAction::SettingTurnTimer
                | MenuAction::SettingResponseTimer
                | MenuAction::SettingPack
                | MenuAction::SettingReducedMotion
        );
        if !side_key || is_cycler {
            if let Some(pos) = targets.0.iter().position(|id| *id == focused) {
                menu.selected = pos;
            }
            apply_action(
                action,
                &mut menu,
                &mut settings,
                &mut context,
                &mut active_match,
                &mut next_screen,
                &mut exit,
                &mut media,
                &mut live2d,
                &mut theme,
                &mut images,
                &mut fonts,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn on_activate(
    event: On<Activate>,
    screen: Res<State<AppScreen>>,
    actions: Query<&MenuAction>,
    targets: Res<MenuTargets>,
    mut menu: ResMut<MenuState>,
    mut settings: ResMut<Settings>,
    mut context: ResMut<AssetContext>,
    mut active_match: ResMut<ActiveMatch>,
    mut next_screen: ResMut<NextState<AppScreen>>,
    mut exit: MessageWriter<AppExit>,
    mut media: ResMut<TableMedia>,
    mut live2d: ResMut<Live2dStage>,
    mut theme: ResMut<Theme>,
    mut images: ResMut<Assets<Image>>,
    mut fonts: ResMut<Assets<Font>>,
) {
    if *screen.get() != AppScreen::Menu {
        return;
    }
    let Ok(&action) = actions.get(event.entity) else {
        return;
    };
    if let Some(pos) = targets.0.iter().position(|id| *id == event.entity) {
        menu.selected = pos;
    }
    apply_action(
        action,
        &mut menu,
        &mut settings,
        &mut context,
        &mut active_match,
        &mut next_screen,
        &mut exit,
        &mut media,
        &mut live2d,
        &mut theme,
        &mut images,
        &mut fonts,
    );
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_action(
    action: MenuAction,
    menu: &mut MenuState,
    settings: &mut Settings,
    context: &mut AssetContext,
    active_match: &mut ActiveMatch,
    next_screen: &mut NextState<AppScreen>,
    exit: &mut MessageWriter<AppExit>,
    media: &mut TableMedia,
    live2d: &mut Live2dStage,
    theme: &mut Theme,
    images: &mut Assets<Image>,
    fonts: &mut Assets<Font>,
) {
    match action {
        MenuAction::OpenNewGame => {
            menu.setup = MatchSetup::new(
                settings.default_difficulty,
                settings.human_seat,
                settings.timers(),
            );
            // Open directly on "Start match" (DECISIONS.md, 2026-12-23).
            menu.open_page(MenuPage::NewGame, 4);
        }
        MenuAction::OpenSaves => {
            menu.refresh_saves(settings);
            menu.open_page(MenuPage::Saves, 0);
        }
        MenuAction::OpenSettings => {
            menu.open_page(MenuPage::Settings, 0);
        }
        MenuAction::Quit => {
            exit.write(AppExit::Success);
        }
        MenuAction::Back => {
            if menu.page == MenuPage::Settings
                && !menu.preview_mode
                && let Err(err) = settings.save_all()
            {
                menu.notice = t!("status-error", error = err.to_string());
                menu.dirty();
                return;
            }
            menu.open_page(MenuPage::Home, 0);
        }
        MenuAction::SetupSeat => {
            menu.setup.next_human_seat();
            menu.dirty();
        }
        MenuAction::SetupDifficulty(seat) => {
            menu.setup.cycle_difficulty(seat);
            menu.dirty();
        }
        MenuAction::SetupCpuDelay => {
            menu.setup.timers.cpu_step_delay_ms = cycle_cpu(menu.setup.timers.cpu_step_delay_ms);
            menu.dirty();
        }
        MenuAction::SetupTurnTimer => {
            menu.setup.timers.turn_timer_ms = cycle_turn(menu.setup.timers.turn_timer_ms);
            menu.dirty();
        }
        MenuAction::SetupResponseTimer => {
            menu.setup.timers.response_timer_ms =
                cycle_response(menu.setup.timers.response_timer_ms);
            menu.dirty();
        }
        MenuAction::StartMatch => {
            let seed = fresh_seed();
            match Match::new(&menu.setup, settings.rules_config(), seed) {
                Ok(session) => {
                    active_match.session = Some(session);
                    active_match.initial_message = t!("status-match-started").to_owned();
                    next_screen.set(AppScreen::Table);
                }
                Err(err) => {
                    menu.notice = t!("status-error", error = err.to_string());
                    menu.dirty();
                }
            }
        }
        MenuAction::LoadSave(index) => {
            let Some(entry) = menu.saves.get(index).cloned() else {
                return;
            };
            match rrmj_app::recordings::read(&entry.path) {
                Ok(recording) => {
                    let resume =
                        ResumeSetup::new(entry, recording, settings.human_seat, settings.timers());
                    match Match::resume_save(resume) {
                        Ok(session) => {
                            let seat_label = rrmj_app::text::seat_name(session.human_seat());
                            active_match.session = Some(session);
                            active_match.initial_message = t!("status-loaded", seat = seat_label);
                            next_screen.set(AppScreen::Table);
                        }
                        Err(err) => {
                            menu.notice = t!("status-error", error = err.to_string());
                            menu.dirty();
                        }
                    }
                }
                Err(err) => {
                    menu.notice = t!("status-error", error = err.to_string());
                    menu.dirty();
                }
            }
        }
        MenuAction::SettingDifficulty => {
            settings.default_difficulty = cycle_difficulty(settings.default_difficulty);
            menu.dirty();
        }
        MenuAction::SettingSeat => {
            settings.human_seat = (settings.human_seat + 1) % 4;
            menu.dirty();
        }
        MenuAction::SettingCpuDelay => {
            settings.cpu_step_delay_ms = cycle_cpu(settings.cpu_step_delay_ms);
            menu.dirty();
        }
        MenuAction::SettingTurnTimer => {
            settings.turn_timer_ms = cycle_turn(settings.turn_timer_ms);
            menu.dirty();
        }
        MenuAction::SettingResponseTimer => {
            settings.response_timer_ms = cycle_response(settings.response_timer_ms);
            menu.dirty();
        }
        MenuAction::SettingReducedMotion => {
            settings.reduced_motion = !settings.reduced_motion;
            menu.dirty();
        }
        MenuAction::SettingPack => {
            cycle_pack(menu, settings, context, media, live2d, theme, images, fonts);
            menu.dirty();
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn cycle_pack(
    menu: &mut MenuState,
    settings: &mut Settings,
    context: &mut AssetContext,
    media: &mut TableMedia,
    live2d: &mut Live2dStage,
    theme: &mut Theme,
    images: &mut Assets<Image>,
    fonts: &mut Assets<Font>,
) {
    if menu.packs.is_empty() {
        settings.pack = None;
        return;
    }
    let next = match settings.pack.as_deref() {
        None => Some(menu.packs[0].id.clone()),
        Some(current) => menu
            .packs
            .iter()
            .position(|p| p.id == current || p.name == current)
            .and_then(|i| menu.packs.get(i + 1).map(|p| p.id.clone())),
    };
    let bundled = menu.assets_dir.join("packs");
    let roots = [settings.locations.packs.as_path(), bundled.as_path()];
    let loaded = match next.as_deref() {
        Some(spec) => match load_pack(spec, &roots) {
            Ok(pack) => Some(pack),
            Err(err) => {
                menu.notice = t!("status-error", error = err.to_string());
                return;
            }
        },
        None => None,
    };
    let catalog = MediaCatalog::new(&menu.assets_dir, loaded);
    match TableMedia::load(&catalog, images) {
        Ok(new_media) => {
            *media = new_media;
            *theme = load_pack_theme(&catalog, fonts);
            let (new_stage, errs) = Live2dStage::load_from_catalog(&catalog, images);
            for err in errs {
                tracing::warn!("Live2D model skipped on pack reload: {err}");
            }
            *live2d = new_stage;
            context.catalog = catalog;
            settings.pack = next;
            menu.notice.clear();
        }
        Err(err) => {
            menu.notice = t!("status-error", error = err.to_string());
        }
    }
}

fn fresh_seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(42, |d| d.as_nanos() as u64)
}
