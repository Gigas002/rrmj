//! Resolved runtime [`Settings`] (`cli > config.toml + bevy.toml > defaults`). Nothing
//! below this module sees [`Cli`] or [`FileConfig`].

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use bevy::ecs::resource::Resource;
use rrmj_app::prefs::{DEFAULT_CPU_MS, DEFAULT_RESPONSE_MS, DEFAULT_TURN_MS};
use rrmj_core::ai::Difficulty;
use rrmj_core::rules::{RulesConfig, RulesProfileId, RulesRegistry};
use serde::Serialize;

use crate::cli::Cli;
use crate::config::{self, FileConfig, GuiConfig, Locations, difficulty_name, expand_home};
use crate::error::AppError;

/// Fully resolved settings shared across the Bevy app.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// Explicit `--assets` folder, else `assets/` beside the executable.
    pub assets: Option<PathBuf>,
    /// Active UI language folder name.
    pub language: String,
    /// Shared terminal theme key (preserved when saving `config.toml`).
    pub theme: String,
    /// Rules profile for new matches.
    pub rules_profile: RulesProfileId,
    /// Default CPU strength preset.
    pub default_difficulty: Difficulty,
    /// Preferred human seat (0–3).
    pub human_seat: usize,
    /// Pause between CPU decisions (ms).
    pub cpu_step_delay_ms: u64,
    /// Turn discard timer (ms, 0 = off).
    pub turn_timer_ms: u64,
    /// Call response timer (ms, 0 = off).
    pub response_timer_ms: u64,
    /// Configured recordings directory (written back as configured).
    pub recordings_dir: Option<PathBuf>,
    /// Configured scenarios directory (written back as configured).
    pub scenarios_dir: Option<PathBuf>,
    /// Log level.
    pub log_level: tracing::Level,
    /// Resolved log file path (`--log-file` overrides `config.toml`).
    pub log_file: Option<PathBuf>,
    /// `log_file` from `config.toml` (written back on save).
    pub configured_log_file: Option<PathBuf>,
    /// Active user asset pack (`--pack` overrides `bevy.toml`).
    pub pack: Option<String>,
    /// Reduced motion preference from `bevy.toml`.
    pub reduced_motion: bool,
    /// Path where shared `config.toml` is saved (`None` with `--no-config`).
    pub config_path: Option<PathBuf>,
    /// Path where `bevy.toml` is saved (`None` with `--no-config`).
    pub gui_config_path: Option<PathBuf>,
    /// Default platform locations.
    pub locations: Locations,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            assets: None,
            language: rrmj_i18n::SOURCE_LANGUAGE.into(),
            theme: "default".into(),
            rules_profile: RulesProfileId::Standard,
            default_difficulty: Difficulty::Medium,
            human_seat: 0,
            cpu_step_delay_ms: DEFAULT_CPU_MS,
            turn_timer_ms: DEFAULT_TURN_MS,
            response_timer_ms: DEFAULT_RESPONSE_MS,
            recordings_dir: None,
            scenarios_dir: None,
            log_level: tracing::Level::INFO,
            log_file: None,
            configured_log_file: None,
            pack: None,
            reduced_motion: false,
            config_path: None,
            gui_config_path: None,
            locations: Locations::default(),
        }
    }
}

impl Settings {
    /// Loads `config.toml` and `bevy.toml` and merges them with `cli` over defaults.
    ///
    /// # Errors
    ///
    /// [`AppError::Read`] or [`AppError::Config`].
    pub fn load(cli: &Cli, locations: Locations) -> Result<Self, AppError> {
        let (config_path, file) =
            config::load(cli.no_config, cli.config.as_deref(), &locations.config)?;
        let (gui_config_path, gui) = if cli.no_config {
            (None, GuiConfig::default())
        } else {
            let gui = GuiConfig::read_optional(&locations.gui_config)?;
            (Some(locations.gui_config.clone()), gui)
        };
        Self::resolve(cli, &file, &gui, config_path, gui_config_path, locations)
    }

    /// Merges `cli`, `file`, and `gui` over [`Settings::default`].
    ///
    /// # Errors
    ///
    /// [`AppError::Config`] if `rules_profile` is unknown.
    pub fn resolve(
        cli: &Cli,
        file: &FileConfig,
        gui: &GuiConfig,
        config_path: Option<PathBuf>,
        gui_config_path: Option<PathBuf>,
        locations: Locations,
    ) -> Result<Self, AppError> {
        let defaults = Self::default();
        if let Some(profile) = file.rules_profile {
            RulesRegistry::get(profile).map_err(|err| AppError::Config {
                path: config_path.clone().unwrap_or_default(),
                detail: format!("rules_profile: {err}"),
            })?;
        }
        Ok(Self {
            assets: cli.assets.clone(),
            language: file.language.clone().unwrap_or(defaults.language),
            theme: file.theme.clone().unwrap_or(defaults.theme),
            rules_profile: file.rules_profile.unwrap_or(defaults.rules_profile),
            default_difficulty: file
                .default_difficulty
                .unwrap_or(defaults.default_difficulty),
            human_seat: file.human_seat.unwrap_or(defaults.human_seat),
            cpu_step_delay_ms: file.cpu_step_delay_ms.unwrap_or(defaults.cpu_step_delay_ms),
            turn_timer_ms: file.turn_timer_ms.unwrap_or(defaults.turn_timer_ms),
            response_timer_ms: file.response_timer_ms.unwrap_or(defaults.response_timer_ms),
            recordings_dir: file.recordings_dir.clone(),
            scenarios_dir: file.scenarios_dir.clone(),
            log_level: file.log_level.unwrap_or(defaults.log_level),
            log_file: cli.log_file.clone().or_else(|| {
                let home = locations.home.as_deref();
                file.log_file.as_deref().map(|path| expand_home(path, home))
            }),
            configured_log_file: file.log_file.clone(),
            pack: cli.pack.clone().or_else(|| gui.pack.clone()),
            reduced_motion: gui.reduced_motion,
            config_path,
            gui_config_path,
            locations,
        })
    }

    /// Match pacing timers snapped to presets.
    pub fn timers(&self) -> rrmj_app::Timers {
        rrmj_app::Timers::new(
            self.cpu_step_delay_ms,
            self.turn_timer_ms,
            self.response_timer_ms,
        )
    }

    /// Resolved recordings directory (expanding `~`).
    pub fn resolved_recordings_dir(&self) -> PathBuf {
        self.recordings_dir.as_deref().map_or_else(
            || self.locations.recordings.clone(),
            |dir| expand_home(dir, self.locations.home.as_deref()),
        )
    }

    /// Rules config for new matches.
    pub fn rules_config(&self) -> RulesConfig {
        RulesConfig::default_for(self.rules_profile)
    }

    /// Atomically persists shared settings to `config.toml` and GUI settings to `bevy.toml`
    /// (no-op with `--no-config`).
    ///
    /// # Errors
    ///
    /// [`AppError::Config`] or [`AppError::App`].
    pub fn save_all(&self) -> Result<(), AppError> {
        if let Some(path) = &self.config_path {
            let saved = SavedConfig {
                language: &self.language,
                theme: &self.theme,
                rules_profile: self.rules_profile.as_str(),
                default_difficulty: difficulty_name(self.default_difficulty),
                human_seat: self.human_seat,
                cpu_step_delay_ms: self.cpu_step_delay_ms,
                turn_timer_ms: self.turn_timer_ms,
                response_timer_ms: self.response_timer_ms,
                recordings_dir: self.recordings_dir.as_deref(),
                scenarios_dir: self.scenarios_dir.as_deref(),
                log_level: self.log_level.as_str().to_ascii_lowercase(),
                log_file: self.configured_log_file.as_deref(),
            };
            let body = format!(
                "# rrmj settings: see examples/config.toml for every key.\n\n{}",
                toml::to_string(&saved).map_err(|err| AppError::Config {
                    path: path.clone(),
                    detail: err.to_string(),
                })?
            );
            rrmj_app::files::write_text(path, &body)?;
        }
        if let Some(path) = &self.gui_config_path {
            let gui = GuiConfig {
                pack: self.pack.clone(),
                reduced_motion: self.reduced_motion,
            };
            let body = format!(
                "# rrmj-bevy GUI preferences.\n\n{}",
                toml::to_string(&gui).map_err(|err| AppError::Config {
                    path: path.clone(),
                    detail: err.to_string(),
                })?
            );
            rrmj_app::files::write_text(path, &body)?;
        }
        Ok(())
    }
}

#[derive(Serialize)]
struct SavedConfig<'a> {
    language: &'a str,
    theme: &'a str,
    rules_profile: &'a str,
    default_difficulty: &'a str,
    human_seat: usize,
    cpu_step_delay_ms: u64,
    turn_timer_ms: u64,
    response_timer_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    recordings_dir: Option<&'a Path>,
    #[serde(skip_serializing_if = "Option::is_none")]
    scenarios_dir: Option<&'a Path>,
    log_level: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    log_file: Option<&'a Path>,
}
