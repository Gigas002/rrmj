//! Pure-Rust Live2D Cubism runtime, procedural mahjong reactions, and Bevy image stage
//! powered by [`mocari`].
//!
//! Each active seat (plus the optional Main Menu host) owns an independent
//! [`Live2dInstance`] that shares its underlying `.moc3` geometry and decoded PNG texture
//! atlases via `Arc` while animating blinking, breathing, lip-sync, custom `.motion3.json`
//! / `.exp3.json` clips, and procedural call reactions (`Pon`, `Chi`, `Kan`, `Riichi`,
//! `Ron`, `Tsumo`, `Draw`, `Discard`).

mod raster;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::f32::consts::TAU;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use bevy::asset::{Assets, Handle, RenderAssetUsages};
use bevy::ecs::resource::Resource;
use bevy::image::Image;
use mocari::animation::{Breath, EyeBlink, LookAt};
use mocari::assets::{AssetSource, RuntimeModel, load_model_runtime_from_source};
use mocari::expression::ExpressionManager;
use mocari::json::{Expression3, Motion3};
use mocari::motion::{MotionManager, MotionPlayer, MotionPriority};

use crate::Error;
use crate::catalog::{CharacterBinding, MediaCatalog};
use crate::live2d::raster::{PortraitFrame, RasterScratch, rasterize_meshes};
use crate::svg::MAX_MEDIA_BYTES;

/// Default RGBA8 render target resolution for a per-seat Live2D character stage
/// (crisp HiDPI for `144×180` / `152×188` seat stages and zoomed-in cut-ins).
pub const LIVE2D_PORTRAIT_SIZE: (u32, u32) = (224, 280);
/// Default RGBA8 render target resolution for the Main Menu host Live2D stage.
pub const LIVE2D_HOST_SIZE: (u32, u32) = (240, 300);

/// Target redraw interval (~24 FPS) for animated Live2D portraits.
const FRAME_INTERVAL_SECS: f32 = 1.0 / 24.0;

/// Mahjong table events that drive character animations, expressions, and speech bubbles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReactionKind {
    /// Calm idle breathing, blinking, and gentle sway.
    Idle,
    /// Open triplet call (`Pon!`).
    Pon,
    /// Open sequence call (`Chi!`).
    Chi,
    /// Quad call (`Kan!`).
    Kan,
    /// Riichi declaration (`Riichi!`).
    Riichi,
    /// Win by discard (`Ron!`).
    Ron,
    /// Self-drawn win (`Tsumo!`).
    Tsumo,
    /// Drawing a tile from the wall.
    Draw,
    /// Discarding a tile to the river.
    Discard,
}

impl ReactionKind {
    /// Lowercase manifest key used in `[characters.<id>.motions]`, `expressions`, and `phrases`.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Pon => "pon",
            Self::Chi => "chi",
            Self::Kan => "kan",
            Self::Riichi => "riichi",
            Self::Ron => "ron",
            Self::Tsumo => "tsumo",
            Self::Draw => "draw",
            Self::Discard => "discard",
        }
    }

    /// Default procedural reaction duration in seconds.
    pub const fn duration(self) -> f32 {
        match self {
            Self::Idle => 0.0,
            Self::Chi | Self::Pon => 1.55,
            Self::Kan => 1.8,
            Self::Riichi => 2.2,
            Self::Ron | Self::Tsumo => 2.6,
            Self::Draw | Self::Discard => 0.6,
        }
    }
}

/// One animated Live2D character instance (independent state, shared texture/mesh tables).
#[derive(Debug)]
pub struct Live2dInstance {
    model: RuntimeModel,
    frame: PortraitFrame,
    width: u32,
    height: u32,
    motions: MotionManager,
    expressions: ExpressionManager,
    eye_blink: EyeBlink,
    breath: Breath,
    look_at: LookAt,
    loaded_motions: BTreeMap<String, Arc<Motion3>>,
    loaded_expressions: BTreeMap<String, Expression3>,
    phrases: BTreeMap<String, String>,
    idle_clock: f32,
    gaze_timer: f32,
    gaze_step: u32,
    active_reaction: ReactionKind,
    reaction_elapsed: f32,
    dirty: bool,
}

impl Live2dInstance {
    /// Loads a Live2D character from `binding` for a `width × height` portrait target.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidLive2d`] if the `.model3.json`, `.moc3`, or any referenced
    /// texture cannot be loaded safely within the model directory and size bounds.
    pub fn load(binding: &CharacterBinding, width: u32, height: u32) -> Result<Self, Error> {
        let model = load_bounded_runtime(&binding.model_path)?;
        Ok(Self::from_blueprint(model, binding, width, height, 0.0))
    }

    /// Creates a new independent character instance cloning an already-loaded
    /// [`RuntimeModel`] blueprint (sharing heavy `.moc3` and texture `Arc`s).
    fn from_blueprint(
        mut model: RuntimeModel,
        binding: &CharacterBinding,
        width: u32,
        height: u32,
        phase_offset: f32,
    ) -> Self {
        let _ = model.runtime_mut().update_meshes();
        let frame = PortraitFrame::compute(
            model.runtime().meshes(),
            model.runtime().canvas(),
            width,
            height,
            binding.scale,
            binding.offset_x,
            binding.offset_y,
        );
        let loaded_motions = load_optional_motions(&binding.motions);
        let loaded_expressions = load_optional_expressions(&binding.expressions);

        // Give each seat its own slightly different blink cadence so seats never sync up.
        let blink_interval = 3.2 + (phase_offset * 1.13).rem_euclid(2.2);
        let mut look_at = LookAt::default();
        look_at.set_response(5.5);

        let mut instance = Self {
            model,
            frame,
            width,
            height,
            motions: MotionManager::new(),
            expressions: ExpressionManager::new(),
            eye_blink: EyeBlink::new(blink_interval, 0.09, 0.05, 0.14),
            breath: Breath::default(),
            look_at,
            loaded_motions,
            loaded_expressions,
            phrases: binding.phrases.clone(),
            idle_clock: phase_offset * 2.3,
            gaze_timer: 1.4 + (phase_offset * 0.7).rem_euclid(2.1),
            gaze_step: (phase_offset * 7.0) as u32,
            active_reaction: ReactionKind::Idle,
            reaction_elapsed: 0.0,
            dirty: true,
        };

        // Do NOT loop a repetitive tap/wave motion during idle: organic breathing,
        // blinking, and subtle gaze shifts keep idle calm and natural.
        if phase_offset > 0.0 {
            instance.eye_blink.update(
                instance.model.runtime_mut(),
                &instance.motions,
                phase_offset,
            );
        }
        instance.update(0.0, false);
        instance
    }

    /// Custom callout phrase configured for `kind` in `pack.toml`, if any.
    pub fn phrase(&self, kind: ReactionKind) -> Option<&str> {
        self.phrases.get(kind.key()).map(String::as_str)
    }

    /// Currently active reaction kind.
    pub const fn active_reaction(&self) -> ReactionKind {
        self.active_reaction
    }

    /// Target render dimensions `(width, height)`.
    pub const fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Triggers a mahjong reaction: plays matching custom `.motion3.json` (one-shot, never
    /// stuck looping) and `.exp3.json` clips when provided, layered with distinct procedural
    /// Cubism choreography and syllabic lip-sync.
    pub fn trigger(&mut self, kind: ReactionKind) {
        self.active_reaction = kind;
        self.reaction_elapsed = 0.0;
        self.dirty = true;

        let key = kind.key();
        if kind == ReactionKind::Idle {
            self.motions.stop_all();
            self.expressions.stop_all();
            return;
        }
        if let Some(motion) = self.loaded_motions.get(key) {
            // Force one-shot playback so a model's looping flag never repeats the clip
            // endlessly after the call is over.
            let mut player = MotionPlayer::new_once((**motion).clone());
            player.set_loop_fade_in(false);
            player.set_fade_times(0.15, 0.35);
            self.motions.play(player, MotionPriority::Force);
        } else {
            self.motions.stop_all();
        }
        if let Some(expr) = self.loaded_expressions.get(key).cloned() {
            self.expressions.play(expr);
        }
    }

    /// Advances animation state, physics, and deformed meshes by `dt` seconds.
    pub fn update(&mut self, dt: f32, reduced_motion: bool) {
        let step = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.idle_clock += step;
        if self.active_reaction != ReactionKind::Idle {
            self.reaction_elapsed += step;
            let dur = self.active_reaction.duration();
            if dur > 0.0 && self.reaction_elapsed >= dur {
                self.active_reaction = ReactionKind::Idle;
                self.reaction_elapsed = 0.0;
                self.motions.stop_all();
                self.expressions.stop_all();
                self.dirty = true;
            }
        }

        // Organic, non-repeating gaze targets during idle (deterministic hash sequence).
        if !reduced_motion && self.active_reaction == ReactionKind::Idle {
            self.gaze_timer -= step;
            if self.gaze_timer <= 0.0 {
                self.gaze_step = self.gaze_step.wrapping_add(1);
                let (gx, gy, hold) = next_idle_gaze(self.gaze_step);
                self.look_at.set_target(gx, gy);
                self.gaze_timer = hold;
            }
        } else {
            self.look_at.set_target(0.0, 0.0);
        }

        let runtime = self.model.runtime_mut();
        runtime.reset_parameters();
        runtime.reset_part_opacities();
        runtime.set_opacity(1.0);

        if !reduced_motion {
            self.motions.tick(step);
            self.motions.apply(runtime);
            self.eye_blink.update(runtime, &self.motions, step);
            self.expressions.tick(step);
            self.expressions.apply(runtime);
            self.breath.update(runtime, step);
            self.look_at.update(runtime, step);
        } else {
            // Keep calm static expression without continuous oscillation.
            self.expressions.tick(step);
            self.expressions.apply(runtime);
        }

        apply_procedural_pose(
            runtime,
            self.idle_clock,
            self.active_reaction,
            self.reaction_elapsed,
            reduced_motion,
        );

        runtime.apply_parameter_overrides();
        if !reduced_motion {
            runtime.apply_physics(step);
        }
        runtime.apply_pose(step);
        let _ = runtime.update_meshes();
    }

    /// Rasterizes the current deformed pose into straight-alpha RGBA8 pixels
    /// (`width * height * 4` bytes).
    pub fn render_rgba(&self, out_rgba: &mut [u8]) {
        let mut scratch = RasterScratch::default();
        self.render_rgba_with_scratch(&mut scratch, out_rgba);
    }

    pub(crate) fn render_rgba_with_scratch(
        &self,
        scratch: &mut RasterScratch,
        out_rgba: &mut [u8],
    ) {
        rasterize_meshes(
            self.model.runtime().meshes(),
            self.model.textures(),
            self.frame,
            self.width,
            self.height,
            scratch,
            out_rgba,
        );
    }
}

struct Live2dSlotEntry {
    instance: Live2dInstance,
    image: Handle<Image>,
    accum_dt: f32,
}

/// Bevy [`Resource`] managing live animated Live2D models for the Main Menu host and the
/// four mahjong table seats.
#[derive(Resource, Default)]
pub struct Live2dStage {
    blueprints: BTreeMap<PathBuf, RuntimeModel>,
    host: Option<Live2dSlotEntry>,
    seats: [Option<Live2dSlotEntry>; 4],
    scratch: RasterScratch,
}

impl Live2dStage {
    /// Loads any Live2D host and default seat characters declared in `catalog` into Bevy
    /// [`Assets<Image>`].
    ///
    /// Seat models that fail to load are skipped gracefully (returning the error list for
    /// logging) so a broken optional rig never crashes the game.
    pub fn load_from_catalog(
        catalog: &MediaCatalog,
        images: &mut Assets<Image>,
    ) -> (Self, Vec<Error>) {
        let mut stage = Self::default();
        let mut errors = Vec::new();

        if let Some(binding) = catalog.host_character() {
            match stage.spawn_entry(&binding, LIVE2D_HOST_SIZE, 0.0, images) {
                Ok(entry) => stage.host = Some(entry),
                Err(err) => errors.push(err),
            }
        }

        let default_winds = ["east", "south", "west", "north"];
        stage.rebind_seats(catalog, default_winds, 0, images, &mut errors);
        (stage, errors)
    }

    /// Rebinds the four table seat slots (`0..4`) to match a match's current wind order and
    /// `human_seat` index, reusing cached model blueprints for near-instant switching.
    pub fn rebind_seats(
        &mut self,
        catalog: &MediaCatalog,
        seat_winds: [&str; 4],
        human_seat: usize,
        images: &mut Assets<Image>,
        errors: &mut Vec<Error>,
    ) {
        for (seat_idx, wind) in seat_winds.iter().enumerate() {
            let is_human = seat_idx == human_seat;
            self.seats[seat_idx] = None;
            if let Some(binding) = catalog.seat_character(wind, is_human) {
                let phase = seat_idx as f32 * 0.95;
                match self.spawn_entry(&binding, LIVE2D_PORTRAIT_SIZE, phase, images) {
                    Ok(entry) => self.seats[seat_idx] = Some(entry),
                    Err(err) => errors.push(err),
                }
            }
        }
    }

    /// Bevy [`Handle<Image>`] for the Main Menu host Live2D model, if configured.
    pub fn host_image(&self) -> Option<Handle<Image>> {
        self.host.as_ref().map(|entry| entry.image.clone())
    }

    /// Bevy [`Handle<Image>`] for table seat `seat` (`0..4`), if configured.
    pub fn seat_image(&self, seat: usize) -> Option<Handle<Image>> {
        self.seats
            .get(seat)
            .and_then(|slot| slot.as_ref())
            .map(|entry| entry.image.clone())
    }

    /// Custom callout phrase for `seat` and `kind` from the active pack, if configured.
    pub fn seat_phrase(&self, seat: usize, kind: ReactionKind) -> Option<&str> {
        self.seats
            .get(seat)
            .and_then(|slot| slot.as_ref())
            .and_then(|entry| entry.instance.phrase(kind))
    }

    /// Triggers a reaction animation on table `seat` (`0..4`).
    pub fn trigger_seat(&mut self, seat: usize, kind: ReactionKind) {
        if let Some(Some(entry)) = self.seats.get_mut(seat) {
            entry.instance.trigger(kind);
        }
    }

    /// Triggers a reaction animation on the Main Menu host model, if present.
    pub fn trigger_host(&mut self, kind: ReactionKind) {
        if let Some(entry) = &mut self.host {
            entry.instance.trigger(kind);
        }
    }

    /// Advances and re-rasterizes active Live2D textures at up to ~24 FPS.
    ///
    /// Pass `animate_host = true` while on the Main Menu and `animate_seats = true` while
    /// on the Table so off-screen slots do zero CPU work.
    pub fn tick(
        &mut self,
        dt: f32,
        reduced_motion: bool,
        animate_host: bool,
        animate_seats: bool,
        images: &mut Assets<Image>,
    ) {
        let scratch = &mut self.scratch;
        if animate_host && let Some(entry) = &mut self.host {
            tick_slot(entry, dt, reduced_motion, scratch, images);
        }
        if animate_seats {
            for entry in self.seats.iter_mut().flatten() {
                tick_slot(entry, dt, reduced_motion, scratch, images);
            }
        }
    }

    /// Number of loaded seat Live2D rigs (`0..=4`).
    pub fn loaded_seat_count(&self) -> usize {
        self.seats.iter().filter(|s| s.is_some()).count()
    }

    fn spawn_entry(
        &mut self,
        binding: &CharacterBinding,
        (width, height): (u32, u32),
        phase: f32,
        images: &mut Assets<Image>,
    ) -> Result<Live2dSlotEntry, Error> {
        let blueprint = if let Some(cached) = self.blueprints.get(&binding.model_path) {
            cached.clone()
        } else {
            let loaded = load_bounded_runtime(&binding.model_path)?;
            self.blueprints
                .insert(binding.model_path.clone(), loaded.clone());
            loaded
        };

        let mut instance = Live2dInstance::from_blueprint(blueprint, binding, width, height, phase);
        let mut rgba = vec![0u8; (width * height * 4) as usize];
        instance.render_rgba_with_scratch(&mut self.scratch, &mut rgba);
        instance.dirty = false;

        let mut img = Image::default_uninit();
        img.texture_descriptor.size.width = width;
        img.texture_descriptor.size.height = height;
        img.data = Some(rgba);
        img.asset_usage = RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD;

        Ok(Live2dSlotEntry {
            instance,
            image: images.add(img),
            accum_dt: 0.0,
        })
    }
}

fn tick_slot(
    entry: &mut Live2dSlotEntry,
    dt: f32,
    reduced_motion: bool,
    scratch: &mut RasterScratch,
    images: &mut Assets<Image>,
) {
    entry.accum_dt += if dt.is_finite() { dt.max(0.0) } else { 0.0 };
    let should_render = if reduced_motion {
        entry.instance.dirty
    } else {
        entry.instance.dirty || entry.accum_dt >= FRAME_INTERVAL_SECS
    };
    if !should_render {
        return;
    }

    let step = entry.accum_dt.min(0.1);
    entry.accum_dt = 0.0;
    entry.instance.update(step, reduced_motion);
    entry.instance.dirty = false;

    if let Some(mut image) = images.get_mut(&entry.image) {
        let (w, h) = entry.instance.size();
        let expected = (w * h * 4) as usize;
        let data = image.data.get_or_insert_with(|| vec![0u8; expected]);
        if data.len() != expected {
            data.resize(expected, 0);
        }
        entry.instance.render_rgba_with_scratch(scratch, data);
    }
}

/// Picks a subtle, non-repeating idle gaze target `(x, y)` and hold duration from a
/// deterministic step counter.
fn next_idle_gaze(step: u32) -> (f32, f32, f32) {
    let h = step.wrapping_mul(2_654_435_761) ^ (step >> 3);
    let u = ((h & 0xFF) as f32 / 255.0) * 2.0 - 1.0;
    let v = (((h >> 8) & 0xFF) as f32 / 255.0) * 2.0 - 1.0;
    let w = ((h >> 16) & 0xFF) as f32 / 255.0;
    // Keep gaze subtle and slightly biased downward toward the mahjong table.
    let gx = u * 0.32;
    let gy = v * 0.18 - 0.08;
    let hold = 2.4 + w * 2.6;
    (gx, gy, hold)
}

/// Applies expressive, distinct procedural Cubism choreography for organic idle sway and
/// every mahjong reaction (`Chi`, `Pon`, `Kan`, `Riichi`, `Ron`, `Tsumo`, `Draw`, `Discard`).
fn apply_procedural_pose(
    runtime: &mut mocari::ModelRuntime,
    idle_clock: f32,
    reaction: ReactionKind,
    elapsed: f32,
    reduced_motion: bool,
) {
    if !reduced_motion && reaction == ReactionKind::Idle {
        // Incommensurate slow harmonics so idle sway never feels like a short loop.
        let sway_x = (idle_clock * 0.43).sin() * 2.8 + (idle_clock * 0.71).cos() * 1.4;
        let sway_z = (idle_clock * 0.29).cos() * 2.2 + (idle_clock * 0.61).sin() * 0.9;
        let sway_y = (idle_clock * 0.37).sin() * 1.6;
        add_param(runtime, "ParamAngleX", sway_x);
        add_param(runtime, "ParamAngleY", sway_y);
        add_param(runtime, "ParamAngleZ", sway_z);
        add_param(runtime, "ParamBodyAngleX", sway_x * 0.45);
        add_param(runtime, "ParamBodyAngleZ", sway_z * 0.35);
    }

    if reaction == ReactionKind::Idle {
        return;
    }

    let duration = reaction.duration().max(0.01);
    let t = (elapsed / duration).clamp(0.0, 1.0);
    let env = if reduced_motion {
        if t < 0.85 { 1.0 } else { (1.0 - t) / 0.15 }
    } else {
        let attack = (t / 0.10).min(1.0);
        let release = ((1.0 - t) / 0.24).min(1.0);
        (attack * release).clamp(0.0, 1.0)
    };

    match reaction {
        ReactionKind::Idle => {}
        ReactionKind::Chi => {
            // Brisk side-glance left toward kamicha + snappy double-nod + bright eyes.
            let nod = if reduced_motion {
                -8.0
            } else {
                (t * TAU * 2.0).sin() * 12.0 - 5.0
            };
            let mouth = if reduced_motion {
                0.45
            } else {
                ((t * TAU * 1.5).sin().max(0.0)) * 0.85
            };
            add_param(runtime, "ParamAngleX", -18.0 * env);
            add_param(runtime, "ParamAngleY", nod * env);
            add_param(runtime, "ParamAngleZ", -9.0 * env);
            add_param(runtime, "ParamBodyAngleX", -5.5 * env);
            add_param(runtime, "ParamEyeBallX", -0.75 * env);
            add_param(runtime, "ParamBrowLY", 0.55 * env);
            add_param(runtime, "ParamBrowRY", 0.55 * env);
            add_param(runtime, "ParamMouthForm", 0.45 * env);
            add_param(runtime, "ParamMouthOpenY", mouth * env);
        }
        ReactionKind::Pon => {
            // Energetic upward pop + cheerful tilt + sparkling open eyes.
            let pop = if reduced_motion {
                10.0
            } else {
                (t * TAU * 1.6).sin() * 16.0 + 6.0
            };
            let mouth = if reduced_motion {
                0.55
            } else {
                (t * TAU * 2.4).sin().abs() * 0.92
            };
            add_param(runtime, "ParamAngleX", 10.0 * env);
            add_param(runtime, "ParamAngleY", pop * env);
            add_param(runtime, "ParamAngleZ", 15.0 * env);
            add_param(runtime, "ParamBodyAngleX", 6.0 * env);
            add_param(runtime, "ParamBodyAngleY", 5.0 * env);
            add_param(runtime, "ParamBrowLY", 0.65 * env);
            add_param(runtime, "ParamBrowRY", 0.65 * env);
            add_param(runtime, "ParamMouthForm", 0.65 * env);
            add_param(runtime, "ParamMouthOpenY", mouth * env);
        }
        ReactionKind::Kan => {
            // Dramatic lean back then heavy confident forward slam + booming shout.
            let arc = if reduced_motion {
                -10.0
            } else if t < 0.3 {
                14.0 * (t / 0.3)
            } else {
                14.0 - 28.0 * ((t - 0.3) / 0.7).min(1.0)
            };
            let mouth = if reduced_motion {
                0.75
            } else {
                (0.45 + 0.5 * (t * TAU * 1.4).sin().abs()) * env
            };
            add_param(runtime, "ParamAngleY", arc * env);
            add_param(runtime, "ParamAngleZ", -12.0 * env);
            add_param(runtime, "ParamBodyAngleZ", -8.0 * env);
            add_param(runtime, "ParamBodyAngleX", 7.0 * env);
            add_param(runtime, "ParamBrowLY", 0.7 * env);
            add_param(runtime, "ParamBrowRY", 0.7 * env);
            add_param(runtime, "ParamMouthOpenY", mouth);
            add_param(runtime, "ParamMouthForm", 0.25 * env);
        }
        ReactionKind::Riichi => {
            // Intense focused lean forward, narrowed determined eyes, furrowed brows,
            // dramatic slow head sweep + 2-syllable Rii-chi! lip-sync.
            let sweep = if reduced_motion {
                14.0
            } else {
                -10.0 + 26.0 * (t * 1.4).min(1.0)
            };
            let mouth = if reduced_motion {
                0.5
            } else {
                (t * TAU * 2.2).sin().abs() * 0.92
            };
            add_param(runtime, "ParamAngleX", sweep * env);
            add_param(runtime, "ParamAngleY", -13.0 * env);
            add_param(runtime, "ParamAngleZ", -7.0 * env);
            add_param(runtime, "ParamBodyAngleX", 5.0 * env);
            add_param(runtime, "ParamBodyAngleZ", -6.0 * env);
            add_param(runtime, "ParamEyeLOpen", -0.26 * env);
            add_param(runtime, "ParamEyeROpen", -0.26 * env);
            add_param(runtime, "ParamBrowLY", -0.6 * env);
            add_param(runtime, "ParamBrowRY", -0.6 * env);
            add_param(runtime, "ParamBrowLAngle", -0.5 * env);
            add_param(runtime, "ParamBrowRAngle", -0.5 * env);
            add_param(runtime, "ParamMouthOpenY", mouth * env);
        }
        ReactionKind::Ron => {
            // Explosive whip-turn snap + intense triumphant grin + sharp exclamation!
            let whip = if reduced_motion {
                -16.0
            } else {
                -22.0 * (t * TAU * 0.75).cos()
            };
            let pulse = if reduced_motion {
                -8.0
            } else {
                (t * TAU * 3.0).sin() * 14.0 - 6.0
            };
            let mouth = if reduced_motion {
                0.8
            } else {
                (t * TAU * 3.2).sin().abs() * 1.0
            };
            add_param(runtime, "ParamAngleX", whip * env);
            add_param(runtime, "ParamAngleY", pulse * env);
            add_param(runtime, "ParamAngleZ", -16.0 * env);
            add_param(runtime, "ParamBodyAngleX", -8.0 * env);
            add_param(runtime, "ParamBodyAngleZ", 6.0 * env);
            add_param(runtime, "ParamBrowLY", 0.55 * env);
            add_param(runtime, "ParamBrowRY", 0.55 * env);
            add_param(runtime, "ParamCheek", 0.5 * env);
            add_param(runtime, "ParamMouthForm", 0.95 * env);
            add_param(runtime, "ParamMouthOpenY", mouth * env);
        }
        ReactionKind::Tsumo => {
            // Radiant celebratory joy: beaming crescent smile eyes, blush, happy sway!
            let bounce = if reduced_motion {
                10.0
            } else {
                (t * TAU * 2.5).sin() * 16.0 + 6.0
            };
            let sway = if reduced_motion {
                12.0
            } else {
                (t * TAU * 1.5).sin() * 18.0
            };
            let mouth = if reduced_motion {
                0.65
            } else {
                (t * TAU * 3.4).sin().abs() * 0.92
            };
            add_param(runtime, "ParamAngleY", bounce * env);
            add_param(runtime, "ParamAngleZ", sway * env);
            add_param(runtime, "ParamBodyAngleX", sway * 0.5 * env);
            add_param(runtime, "ParamBodyAngleY", 6.0 * env);
            add_param(runtime, "ParamEyeLSmile", 1.0 * env);
            add_param(runtime, "ParamEyeRSmile", 1.0 * env);
            add_param(runtime, "ParamCheek", 0.9 * env);
            add_param(runtime, "ParamMouthForm", 1.0 * env);
            add_param(runtime, "ParamMouthOpenY", mouth * env);
        }
        ReactionKind::Draw => {
            add_param(runtime, "ParamAngleY", -8.0 * env);
            add_param(runtime, "ParamEyeBallY", -0.65 * env);
        }
        ReactionKind::Discard => {
            add_param(runtime, "ParamAngleY", -6.0 * env);
            add_param(runtime, "ParamAngleX", 7.0 * env);
            add_param(runtime, "ParamEyeBallY", -0.4 * env);
        }
    }
}

fn add_param(runtime: &mut mocari::ModelRuntime, id: &str, delta: f32) {
    if let Some(current) = runtime.parameter_value(id) {
        runtime.set_parameter(id, current + delta);
    }
}

/// Confines all `.model3.json` relative reads to the model's directory and `MAX_MEDIA_BYTES`.
struct BoundedModelAssets {
    root_canon: PathBuf,
}

impl AssetSource for BoundedModelAssets {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        let canon = fs::canonicalize(path)?;
        if !canon.starts_with(&self.root_canon) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("Live2D asset escapes model root: {}", path.display()),
            ));
        }
        let meta = fs::metadata(&canon)?;
        if meta.len() > MAX_MEDIA_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "Live2D asset exceeds {MAX_MEDIA_BYTES} bytes: {}",
                    path.display()
                ),
            ));
        }
        fs::read(&canon)
    }
}

fn load_bounded_runtime(model_path: &Path) -> Result<RuntimeModel, Error> {
    let model_dir = model_path.parent().ok_or_else(|| Error::InvalidLive2d {
        path: model_path.to_owned(),
        detail: "model path has no parent directory".into(),
    })?;
    let root_canon = fs::canonicalize(model_dir).map_err(|source| Error::Read {
        path: model_dir.to_owned(),
        source,
    })?;
    let source = BoundedModelAssets { root_canon };
    load_model_runtime_from_source(model_path, &source).map_err(|err| Error::InvalidLive2d {
        path: model_path.to_owned(),
        detail: err.to_string(),
    })
}

fn load_optional_motions(paths: &BTreeMap<String, PathBuf>) -> BTreeMap<String, Arc<Motion3>> {
    let mut loaded = BTreeMap::new();
    for (key, path) in paths {
        let Ok(bytes) = crate::svg::read_bounded(path) else {
            continue;
        };
        let Ok(text) = String::from_utf8(bytes) else {
            continue;
        };
        if let Ok(motion) = Motion3::from_json_str(&text) {
            loaded.insert(key.clone(), Arc::new(motion));
        }
    }
    loaded
}

fn load_optional_expressions(paths: &BTreeMap<String, PathBuf>) -> BTreeMap<String, Expression3> {
    let mut loaded = BTreeMap::new();
    for (key, path) in paths {
        let Ok(bytes) = crate::svg::read_bounded(path) else {
            continue;
        };
        let Ok(text) = String::from_utf8(bytes) else {
            continue;
        };
        if let Ok(expr) = Expression3::from_json_str(&text) {
            loaded.insert(key.clone(), expr);
        }
    }
    loaded
}
