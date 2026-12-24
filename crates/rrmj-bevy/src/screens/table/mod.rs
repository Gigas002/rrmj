//! Playable riichi mahjong Table screen and overlays (Pause, Hand Result, Match Over):
//!
//! - `mod.rs`: `TableState`, `TablePlugin`, `rrmj_app::Match` driving loop, keyboard & click
//!   handling.
//! - `view_model/`: pure `build` from `Match` + `TableState` to plain [`view_model::TableVm`].
//! - `view/`: Traditional Riichi Parlour table layout built from `rrmj-bevy-ui` and
//!   `rrmj-bevy-infra` SVG tiles & custom seat portraits.

pub mod view;
pub mod view_model;

#[cfg(test)]
mod tests;

use std::thread::JoinHandle;
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use rrmj_app::decision::TimerKind;
use rrmj_app::recordings::Library;
use rrmj_app::text::{
    HandResultSummary, SeatNames, Standing, describe_event, format_decision_timer,
    summary_from_end_reason, summary_from_events,
};
use rrmj_bevy_infra::live2d::{Live2dStage, ReactionKind};
use rrmj_bevy_ui::atoms::speech_bubble::SpeechTone;
use rrmj_bevy_ui::molecules::callout_cutin::CutinKind;
use rrmj_core::action::{Action, KanIntent};
use rrmj_core::agent::PlayerView;
use rrmj_core::event::Event;
use rrmj_core::hand::MeldKind;
use rrmj_core::scoring::WinType;
use rrmj_core::tile::Tile;
use rrmj_i18n::t;

use crate::app::AssetContext;
use crate::screens::{ActiveMatch, AppScreen};
use crate::settings::Settings;

/// Active speech bubble shown beside a seat's Live2D character stage.
#[derive(Debug, Clone, PartialEq)]
pub struct SeatCallout {
    /// Callout phrase (custom pack override or localized default).
    pub text: String,
    /// Visual tone matching the event (call, riichi, or win).
    pub tone: SpeechTone,
    /// Remaining display lifetime in seconds.
    pub remaining_secs: f32,
}

/// Full-screen arcade/anime callout cut-in currently animating above the table UI.
#[derive(Debug, Clone, PartialEq)]
pub struct ActiveCutin {
    /// Absolute calling seat (`0..4`) for live portrait lookup.
    pub seat: usize,
    /// Formatted calling seat label (e.g. `"South (Right)"`).
    pub seat_name: String,
    /// Callout category driving colors, SVG calligraphy wordmark, and animation.
    pub kind: CutinKind,
    /// Custom pack phrase or localized default callout text.
    pub phrase: String,
    /// Elapsed animation time in seconds.
    pub elapsed: f32,
    /// Total animation duration in seconds.
    pub duration: f32,
}

/// Sub-mode when the human is choosing a discard or special declaration.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum TableMode {
    /// Normal play: clicking a legal tile discards it directly.
    #[default]
    Normal,
    /// Choosing which legal tile to discard for riichi.
    Riichi,
}

/// Modal overlay currently covering the table.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum TableOverlay {
    /// Active play, no modal open.
    #[default]
    None,
    /// Pause dialog (Resume, Save, Main Menu, Quit).
    Pause,
    /// Summary of a finished hand before dealing the next.
    HandResult(HandResultSummary),
    /// Final match standings after the last hand.
    MatchOver(Vec<Standing>),
}

/// Mutable state of the Table screen.
#[derive(Resource, Default)]
pub struct TableState {
    /// Current selection sub-mode.
    pub mode: TableMode,
    /// Active overlay, if any.
    pub overlay: TableOverlay,
    /// Selected hand tile index for keyboard play (`←`/`→` + `Enter`).
    pub cursor: usize,
    /// Latest match event or save status message.
    pub message: String,
    /// Formatted active decision timer (`"turn 28s"`, `"call 4s"`).
    pub timer_label: Option<String>,
    /// Active speech callout bubble per absolute seat (`0..4`).
    pub callouts: [Option<SeatCallout>; 4],
    /// Full-screen callout cut-in currently sweeping across the screen.
    pub active_cutin: Option<ActiveCutin>,
    /// Deferred overlay (e.g. `HandResult`) revealed once a winning `RON!`/`TSUMO!` cut-in ends.
    pub pending_overlay: Option<TableOverlay>,
    /// Monotonic revision bumped whenever the table UI must rebuild.
    pub revision: u64,
    /// Background replay writer handle after match end.
    replay_handle: Option<JoinHandle<Result<(), rrmj_app::Error>>>,
}

impl TableState {
    /// Marks the table dirty so [`view::sync`] rebuilds the UI.
    pub fn dirty(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }
}

/// Interactive actions attached to hand tiles and table/overlay buttons.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableAction {
    /// Click a tile at sorted-hand index `usize`.
    Tile(usize),
    /// Discard the currently selected tile (or declare riichi with it in `TableMode::Riichi`).
    DiscardSelected,
    /// Enter or cancel riichi-discard selection mode.
    ToggleRiichi,
    /// Declare Tsumo.
    Tsumo,
    /// Declare Ron.
    Ron,
    /// Call Pon.
    Pon,
    /// Call Chi option `index`.
    Chi(usize),
    /// Call Open Kan.
    OpenKan,
    /// Declare Closed Kan option `index`.
    ClosedKan(usize),
    /// Declare Added Kan (Kakan) option `index`.
    AddedKan(usize),
    /// Declare Nine Terminals abortive draw.
    AbortNineTerminals,
    /// Pass on a reaction call window.
    Pass,
    /// Open the Pause overlay.
    OpenPause,
    /// Resume from Pause.
    Resume,
    /// Save the match to its default path in the shared recordings library.
    SaveNow,
    /// Return to the Main Menu.
    ReturnToMenu,
    /// Quit the application.
    Quit,
    /// Advance from Hand Result to the next hand or Match Over.
    ContinueAfterHand,
}

/// Marker on the Table screen's root UI entity.
#[derive(Component)]
pub struct TableRoot;

/// Registers the Table screen systems and observers.
pub struct TablePlugin;

impl Plugin for TablePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TableState>()
            .add_systems(OnEnter(AppScreen::Table), enter_table)
            .add_systems(OnExit(AppScreen::Table), exit_table)
            .add_systems(
                Update,
                (
                    tick_match.run_if(in_state(AppScreen::Table)),
                    keyboard.run_if(in_state(AppScreen::Table)),
                    view::sync.run_if(in_state(AppScreen::Table)),
                    view::sync_cutin.run_if(in_state(AppScreen::Table)),
                )
                    .chain(),
            )
            .add_observer(on_activate);
    }
}

#[allow(clippy::too_many_arguments)]
fn enter_table(
    mut active: ResMut<ActiveMatch>,
    mut table: ResMut<TableState>,
    settings: Res<Settings>,
    context: Res<AssetContext>,
    mut live2d: ResMut<Live2dStage>,
    mut images: ResMut<Assets<Image>>,
) {
    *table = TableState {
        message: active.initial_message.clone(),
        revision: 1,
        ..TableState::default()
    };
    if let Some(session) = active.session.as_mut() {
        rebind_live2d_for_session(session, &context, &mut live2d, &mut images);
        match session.settle() {
            Ok(Some((reason, events))) => {
                let names = SeatNames::new(session.game().dealer(), session.human_seat());
                apply_event_reactions(&events, names, &mut table, &mut live2d);
                let summary = summary_from_events(&events, names)
                    .unwrap_or_else(|| summary_from_end_reason(&reason, names));
                table.overlay = TableOverlay::HandResult(summary);
                maybe_write_replay(session, &settings, &mut table);
            }
            Ok(None) => {}
            Err(err) => {
                table.message = t!("status-error", error = err.to_string());
            }
        }
        clamp_cursor(session, &mut table);
        table.dirty();
    }
}

fn exit_table(
    mut commands: Commands,
    roots: Query<Entity, With<TableRoot>>,
    cutins: Query<Entity, With<view::CutinRoot>>,
    mut active: ResMut<ActiveMatch>,
    mut table: ResMut<TableState>,
) {
    for entity in &roots {
        commands.entity(entity).despawn();
    }
    for entity in &cutins {
        commands.entity(entity).despawn();
    }
    if let Some(handle) = table.replay_handle.take() {
        let _ = handle.join();
    }
    active.session = None;
    *table = TableState::default();
}

#[allow(clippy::too_many_arguments)]
fn tick_match(
    time: Res<Time<Real>>,
    settings: Res<Settings>,
    context: Res<AssetContext>,
    mut active: ResMut<ActiveMatch>,
    mut table: ResMut<TableState>,
    mut live2d: ResMut<Live2dStage>,
    mut images: ResMut<Assets<Image>>,
) {
    let dt = time.delta_secs();
    if tick_callouts(&mut table.callouts, dt) {
        table.dirty();
    }
    if tick_cutin(&mut table, dt) {
        table.dirty();
    }
    let Some(session) = active.session.as_mut() else {
        return;
    };
    if table.overlay != TableOverlay::None || table.pending_overlay.is_some() {
        session.hold();
        return;
    }
    let now = time.elapsed();
    let mut events = Vec::new();
    match session.step_cpus(now) {
        Ok(ev) => events.extend(ev),
        Err(err) => {
            table.message = t!("status-error", error = err.to_string());
            table.dirty();
            return;
        }
    }
    if !events.iter().any(ends_hand) {
        match session.run_decision(now) {
            Ok(ev) => events.extend(ev),
            Err(err) => {
                table.message = t!("status-error", error = err.to_string());
                table.dirty();
                return;
            }
        }
    }

    if !events.is_empty() {
        let hand_started = events
            .iter()
            .any(|ev| matches!(ev, Event::HandStarted { .. }));
        handle_events(session, &events, &settings, &mut table, &mut live2d);
        if hand_started {
            rebind_live2d_for_session(session, &context, &mut live2d, &mut images);
        }
    }

    let next_timer = session
        .decision_timer(TimerKind::Turn, now)
        .or_else(|| session.decision_timer(TimerKind::Response, now))
        .map(format_decision_timer);
    if next_timer != table.timer_label {
        table.timer_label = next_timer;
        table.dirty();
    }
}

#[allow(clippy::too_many_arguments)]
fn keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    settings: Res<Settings>,
    mut active: ResMut<ActiveMatch>,
    mut table: ResMut<TableState>,
    mut live2d: ResMut<Live2dStage>,
    mut next_screen: ResMut<NextState<AppScreen>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(session) = active.session.as_mut() else {
        return;
    };

    // Allow skipping a deferred winning cut-in (`RON!` / `TSUMO!`) straight to Hand Result.
    if table.pending_overlay.is_some()
        && keys.any_just_pressed([KeyCode::Enter, KeyCode::Space, KeyCode::Escape])
    {
        finish_cutin(&mut table);
        table.dirty();
        return;
    }

    if keys.just_pressed(KeyCode::Escape) {
        match table.overlay {
            TableOverlay::None => {
                if table.mode != TableMode::Normal {
                    table.mode = TableMode::Normal;
                    table.dirty();
                } else {
                    table.overlay = TableOverlay::Pause;
                    session.hold();
                    table.dirty();
                }
            }
            TableOverlay::Pause => {
                table.overlay = TableOverlay::None;
                table.dirty();
            }
            TableOverlay::HandResult(_) => {
                apply_table_action(
                    TableAction::ContinueAfterHand,
                    session,
                    &settings,
                    &mut table,
                    &mut live2d,
                    &mut next_screen,
                    &mut exit,
                );
            }
            TableOverlay::MatchOver(_) => {
                next_screen.set(AppScreen::Menu);
            }
        }
        return;
    }

    match table.overlay {
        TableOverlay::HandResult(_) => {
            if keys.any_just_pressed([KeyCode::Enter, KeyCode::Space]) {
                apply_table_action(
                    TableAction::ContinueAfterHand,
                    session,
                    &settings,
                    &mut table,
                    &mut live2d,
                    &mut next_screen,
                    &mut exit,
                );
            }
            return;
        }
        TableOverlay::MatchOver(_) => {
            if keys.any_just_pressed([KeyCode::Enter, KeyCode::Space]) {
                next_screen.set(AppScreen::Menu);
            }
            return;
        }
        TableOverlay::Pause => {
            if keys.just_pressed(KeyCode::KeyS) {
                apply_table_action(
                    TableAction::SaveNow,
                    session,
                    &settings,
                    &mut table,
                    &mut live2d,
                    &mut next_screen,
                    &mut exit,
                );
            } else if keys.just_pressed(KeyCode::KeyM) {
                next_screen.set(AppScreen::Menu);
            }
            return;
        }
        TableOverlay::None => {}
    }

    let hand_len = sorted_hand(session).len();
    if hand_len > 0 {
        if keys.just_pressed(KeyCode::ArrowLeft) {
            table.cursor = (table.cursor + hand_len - 1) % hand_len;
            table.dirty();
            return;
        }
        if keys.just_pressed(KeyCode::ArrowRight) {
            table.cursor = (table.cursor + 1) % hand_len;
            table.dirty();
            return;
        }
    }

    let action = if keys.any_just_pressed([KeyCode::Enter, KeyCode::KeyD]) {
        Some(TableAction::DiscardSelected)
    } else if keys.just_pressed(KeyCode::KeyI) {
        Some(TableAction::ToggleRiichi)
    } else if keys.just_pressed(KeyCode::KeyT) {
        Some(TableAction::Tsumo)
    } else if keys.just_pressed(KeyCode::KeyR) {
        Some(TableAction::Ron)
    } else if keys.just_pressed(KeyCode::KeyP) {
        Some(TableAction::Pon)
    } else if keys.just_pressed(KeyCode::KeyC) {
        Some(TableAction::Chi(0))
    } else if keys.just_pressed(KeyCode::KeyK) {
        let menu = session.action_menu();
        if menu.can_open_kan {
            Some(TableAction::OpenKan)
        } else if !menu.closed_kans.is_empty() {
            Some(TableAction::ClosedKan(0))
        } else if !menu.kakan.is_empty() {
            Some(TableAction::AddedKan(0))
        } else {
            None
        }
    } else if keys.any_just_pressed([KeyCode::KeyX, KeyCode::Space]) {
        Some(TableAction::Pass)
    } else {
        None
    };

    if let Some(action) = action {
        apply_table_action(
            action,
            session,
            &settings,
            &mut table,
            &mut live2d,
            &mut next_screen,
            &mut exit,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn on_activate(
    event: On<Activate>,
    screen: Res<State<AppScreen>>,
    actions: Query<&TableAction>,
    settings: Res<Settings>,
    mut active: ResMut<ActiveMatch>,
    mut table: ResMut<TableState>,
    mut live2d: ResMut<Live2dStage>,
    mut next_screen: ResMut<NextState<AppScreen>>,
    mut exit: MessageWriter<AppExit>,
) {
    if *screen.get() != AppScreen::Table {
        return;
    }
    let Ok(&action) = actions.get(event.entity) else {
        return;
    };
    let Some(session) = active.session.as_mut() else {
        return;
    };
    apply_table_action(
        action,
        session,
        &settings,
        &mut table,
        &mut live2d,
        &mut next_screen,
        &mut exit,
    );
}

pub(crate) fn apply_table_action(
    action: TableAction,
    session: &mut rrmj_app::Match,
    settings: &Settings,
    table: &mut TableState,
    live2d: &mut Live2dStage,
    next_screen: &mut NextState<AppScreen>,
    exit: &mut MessageWriter<AppExit>,
) {
    match action {
        TableAction::OpenPause => {
            table.overlay = TableOverlay::Pause;
            session.hold();
            table.dirty();
            return;
        }
        TableAction::Resume => {
            table.overlay = TableOverlay::None;
            table.dirty();
            return;
        }
        TableAction::SaveNow => {
            let library = Library::new(settings.resolved_recordings_dir());
            let path = session.default_save_path(&library);
            let ts = timestamp_string();
            match session.save(&path, &ts) {
                Ok(()) => {
                    table.message = t!("status-saved", path = path.display().to_string());
                }
                Err(err) => {
                    table.message = t!("status-save-failed", error = err.to_string());
                }
            }
            table.dirty();
            return;
        }
        TableAction::ReturnToMenu => {
            next_screen.set(AppScreen::Menu);
            return;
        }
        TableAction::Quit => {
            exit.write(AppExit::Success);
            return;
        }
        TableAction::ContinueAfterHand => {
            if session.game().is_ended() {
                let names = SeatNames::new(session.game().dealer(), session.human_seat());
                table.overlay = TableOverlay::MatchOver(names.standings(session.game().scores()));
            } else {
                table.overlay = TableOverlay::None;
                table.mode = TableMode::Normal;
                table.callouts = Default::default();
                table.active_cutin = None;
                clamp_cursor(session, table);
            }
            table.dirty();
            return;
        }
        _ => {}
    }

    if table.overlay != TableOverlay::None || !session.is_human_turn() {
        return;
    }

    let menu = session.action_menu();
    let engine_action = match action {
        TableAction::ToggleRiichi => {
            if !menu.riichi.is_empty() {
                table.mode = match table.mode {
                    TableMode::Riichi => TableMode::Normal,
                    TableMode::Normal => TableMode::Riichi,
                };
                table.dirty();
            }
            return;
        }
        TableAction::Tile(idx) => {
            let hand = sorted_hand(session);
            let Some(&tile) = hand.get(idx) else {
                return;
            };
            table.cursor = idx;
            match table.mode {
                TableMode::Riichi if menu.riichi.contains(&tile) => {
                    Some(Action::Riichi { discard: tile })
                }
                TableMode::Normal if menu.discards.contains(&tile) => Some(Action::Discard(tile)),
                _ => {
                    table.dirty();
                    return;
                }
            }
        }
        TableAction::DiscardSelected => {
            let hand = sorted_hand(session);
            let Some(&tile) = hand.get(table.cursor) else {
                return;
            };
            match table.mode {
                TableMode::Riichi if menu.riichi.contains(&tile) => {
                    Some(Action::Riichi { discard: tile })
                }
                TableMode::Normal if menu.discards.contains(&tile) => Some(Action::Discard(tile)),
                _ => None,
            }
        }
        TableAction::Tsumo => menu.can_tsumo.then_some(Action::Tsumo),
        TableAction::Ron => menu.can_ron.then_some(Action::Ron),
        TableAction::Pon => menu.can_pon.then_some(Action::Pon),
        TableAction::Chi(i) => menu.chi.get(i).copied().map(|tiles| Action::Chi { tiles }),
        TableAction::OpenKan => menu.can_open_kan.then_some(Action::Kan(KanIntent::Open)),
        TableAction::ClosedKan(i) => menu
            .closed_kans
            .get(i)
            .copied()
            .map(|tile| Action::Kan(KanIntent::Closed { tile })),
        TableAction::AddedKan(i) => menu
            .kakan
            .get(i)
            .copied()
            .map(|meld_index| Action::Kan(KanIntent::Added { meld_index })),
        TableAction::AbortNineTerminals => menu
            .can_abort_nine_terminals
            .then_some(Action::AbortiveNineTerminals),
        TableAction::Pass => menu.can_pass.then_some(Action::Pass),
        _ => None,
    };

    let Some(engine_action) = engine_action else {
        return;
    };

    match session.act_pending(engine_action) {
        Ok(events) => {
            table.mode = TableMode::Normal;
            handle_events(session, &events, settings, table, live2d);
        }
        Err(err) => {
            table.message = t!("status-error", error = err.to_string());
            table.dirty();
        }
    }
}

fn handle_events(
    session: &mut rrmj_app::Match,
    events: &[Event],
    settings: &Settings,
    table: &mut TableState,
    live2d: &mut Live2dStage,
) {
    let names = SeatNames::new(session.game().dealer(), session.human_seat());
    apply_event_reactions(events, names, table, live2d);
    if let Some(last) = events.last() {
        table.message = describe_event(last, names);
    }
    if let Some(summary) = summary_from_events(events, names) {
        let next_overlay = TableOverlay::HandResult(summary);
        if table.active_cutin.is_some() {
            // Let the full-screen RON!/TSUMO! cut-in play before revealing Hand Result.
            table.pending_overlay = Some(next_overlay);
        } else {
            table.overlay = next_overlay;
        }
        maybe_write_replay(session, settings, table);
    } else if session.game().is_ended() {
        let next_overlay = TableOverlay::MatchOver(names.standings(session.game().scores()));
        if table.active_cutin.is_some() {
            table.pending_overlay = Some(next_overlay);
        } else {
            table.overlay = next_overlay;
        }
        maybe_write_replay(session, settings, table);
    }
    clamp_cursor(session, table);
    table.dirty();
}

/// Maps engine [`Event`] items to per-seat Live2D reaction animations, speech bubbles, and
/// full-screen arcade cut-in overlays.
pub(crate) fn apply_event_reactions(
    events: &[Event],
    names: SeatNames,
    table: &mut TableState,
    live2d: &mut Live2dStage,
) {
    let batch_has_win = events.iter().any(|ev| matches!(ev, Event::Won { .. }));
    for event in events {
        match event {
            Event::HandStarted { .. } => {
                if !batch_has_win {
                    table.callouts = Default::default();
                    table.active_cutin = None;
                    table.pending_overlay = None;
                }
            }
            Event::Drawn { seat, .. } | Event::RinshanDrawn { seat, .. } => {
                live2d.trigger_seat(*seat, ReactionKind::Draw);
            }
            Event::Discarded { seat, .. } => {
                live2d.trigger_seat(*seat, ReactionKind::Discard);
            }
            Event::Called { seat, meld, .. } => {
                let (kind, cutin) = match meld {
                    MeldKind::Chi => (ReactionKind::Chi, CutinKind::Chi),
                    MeldKind::Pon => (ReactionKind::Pon, CutinKind::Pon),
                    MeldKind::Kan(_) => (ReactionKind::Kan, CutinKind::Kan),
                };
                trigger_callout(
                    *seat,
                    names.name(*seat),
                    kind,
                    cutin,
                    SpeechTone::Call,
                    2.4,
                    table,
                    live2d,
                );
            }
            Event::KakanDeclared { seat, .. } => {
                trigger_callout(
                    *seat,
                    names.name(*seat),
                    ReactionKind::Kan,
                    CutinKind::Kan,
                    SpeechTone::Call,
                    2.4,
                    table,
                    live2d,
                );
            }
            Event::RiichiDeclared { seat, .. } => {
                trigger_callout(
                    *seat,
                    names.name(*seat),
                    ReactionKind::Riichi,
                    CutinKind::Riichi,
                    SpeechTone::Riichi,
                    2.6,
                    table,
                    live2d,
                );
            }
            Event::Won { seat, scoring } => {
                let (kind, cutin) = match scoring.win_type {
                    WinType::Tsumo => (ReactionKind::Tsumo, CutinKind::Tsumo),
                    WinType::Ron { .. } => (ReactionKind::Ron, CutinKind::Ron),
                };
                trigger_callout(
                    *seat,
                    names.name(*seat),
                    kind,
                    cutin,
                    SpeechTone::Win,
                    3.2,
                    table,
                    live2d,
                );
            }
            _ => {}
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn trigger_callout(
    seat: usize,
    seat_name: String,
    kind: ReactionKind,
    cutin: CutinKind,
    tone: SpeechTone,
    duration_secs: f32,
    table: &mut TableState,
    live2d: &mut Live2dStage,
) {
    live2d.trigger_seat(seat, kind);
    let text = live2d
        .seat_phrase(seat, kind)
        .map(str::to_owned)
        .unwrap_or_else(|| default_call_phrase(kind).to_owned());
    if let Some(slot) = table.callouts.get_mut(seat) {
        *slot = Some(SeatCallout {
            text: text.clone(),
            tone,
            remaining_secs: duration_secs,
        });
    }
    table.active_cutin = Some(ActiveCutin {
        seat,
        seat_name,
        kind: cutin,
        phrase: text,
        elapsed: 0.0,
        duration: cutin.duration(),
    });
}

pub(crate) fn tick_cutin(table: &mut TableState, dt: f32) -> bool {
    let step = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
    let finished = if let Some(cutin) = table.active_cutin.as_mut() {
        cutin.elapsed += step;
        cutin.elapsed >= cutin.duration
    } else {
        false
    };
    if finished {
        finish_cutin(table);
        true
    } else {
        false
    }
}

fn finish_cutin(table: &mut TableState) {
    table.active_cutin = None;
    if let Some(overlay) = table.pending_overlay.take() {
        table.overlay = overlay;
    }
}

fn default_call_phrase(kind: ReactionKind) -> &'static str {
    match kind {
        ReactionKind::Pon => t!("bevy-call-pon"),
        ReactionKind::Chi => t!("bevy-call-chi"),
        ReactionKind::Kan => t!("bevy-call-kan"),
        ReactionKind::Riichi => t!("bevy-call-riichi"),
        ReactionKind::Ron => t!("bevy-call-ron"),
        ReactionKind::Tsumo => t!("bevy-call-tsumo"),
        ReactionKind::Idle | ReactionKind::Draw | ReactionKind::Discard => "",
    }
}

pub(crate) fn tick_callouts(callouts: &mut [Option<SeatCallout>; 4], dt: f32) -> bool {
    let step = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
    let mut changed = false;
    for slot in callouts {
        if let Some(callout) = slot {
            callout.remaining_secs -= step;
            if callout.remaining_secs <= 0.0 {
                *slot = None;
                changed = true;
            }
        }
    }
    changed
}

fn rebind_live2d_for_session(
    session: &rrmj_app::Match,
    context: &AssetContext,
    live2d: &mut Live2dStage,
    images: &mut Assets<Image>,
) {
    let dealer = session.game().dealer();
    let winds = std::array::from_fn(|seat| match (seat + 4 - dealer) % 4 {
        0 => "east",
        1 => "south",
        2 => "west",
        _ => "north",
    });
    let mut errors = Vec::new();
    live2d.rebind_seats(
        &context.catalog,
        winds,
        session.human_seat(),
        images,
        &mut errors,
    );
    for err in errors {
        tracing::warn!("Live2D seat bind skipped: {err}");
    }
}

fn maybe_write_replay(session: &mut rrmj_app::Match, settings: &Settings, table: &mut TableState) {
    if session.game().is_ended() && table.replay_handle.is_none() {
        let library = Library::new(settings.resolved_recordings_dir());
        table.replay_handle = session.write_replay(&library, &timestamp_string());
    }
}

fn ends_hand(event: &Event) -> bool {
    matches!(
        event,
        Event::Won { .. } | Event::ExhaustiveDraw { .. } | Event::AbortiveDraw { .. }
    )
}

/// Orders the human's concealed hand: standing tiles sorted, with the newly drawn tile
/// placed last (when present) so it renders separated on the right like a real riichi hand.
pub(crate) fn ordered_hand(view: &PlayerView) -> (Vec<Tile>, bool) {
    let mut hand = view.own_concealed.clone();
    hand.sort();
    let has_drawn = if let Some(drawn) = view.turn.drawn_tile()
        && hand.len() % 3 == 2
        && let Some(pos) = hand.iter().rposition(|t| *t == drawn)
    {
        let tile = hand.remove(pos);
        hand.push(tile);
        true
    } else {
        false
    };
    (hand, has_drawn)
}

pub(crate) fn sorted_hand(session: &rrmj_app::Match) -> Vec<Tile> {
    let view = PlayerView::from_game(session.game(), session.human_seat());
    ordered_hand(&view).0
}

fn clamp_cursor(session: &rrmj_app::Match, table: &mut TableState) {
    let len = sorted_hand(session).len();
    if len == 0 {
        table.cursor = 0;
    } else if table.cursor >= len {
        table.cursor = len - 1;
    }
}

fn timestamp_string() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    format!("unix-{secs}")
}
