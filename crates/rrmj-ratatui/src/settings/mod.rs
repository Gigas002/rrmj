//! `Settings`: the command line, the config file and the defaults merged, field by field
//! (docs/ARCHITECTURE.md §3). Nothing below this module sees `Cli` or `FileConfig`.

use std::path::{Path, PathBuf};

use rrmj_app::prefs::{DEFAULT_CPU_MS, DEFAULT_RESPONSE_MS, DEFAULT_TURN_MS};
use rrmj_core::ai::Difficulty;
use rrmj_core::rules::{RulesConfig, RulesProfileId, RulesRegistry};

use crate::cli::Cli;
use crate::config::{self, FileConfig, Locations, difficulty_name};
use crate::error::AppError;
use crate::paths::expand_home;
use crate::ui::input::Keybinds;

#[cfg(test)]
mod tests;

/// Fully resolved runtime settings: the only configuration type below this boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// The assets folder `--assets` names; `None` is the one beside the program.
    pub assets: Option<PathBuf>,
    /// The language of the game's texts: one the assets have.
    pub language: String,
    /// The palette's id.
    pub theme: String,
    /// The rules for new matches.
    pub rules_profile: RulesProfileId,
    /// The CPUs' strength in a new match's setup.
    pub default_difficulty: Difficulty,
    /// The player's seat in a new match's setup.
    pub human_seat: usize,
    /// The pause between CPU decisions.
    pub cpu_step_delay_ms: u64,
    /// The time to discard; 0 is off.
    pub turn_timer_ms: u64,
    /// The time to answer a discard; 0 is off.
    pub response_timer_ms: u64,
    /// `recordings_dir` as configured, saved back as written;
    /// [`Settings::resolved_recordings_dir`] is where recordings are.
    pub recordings_dir: Option<PathBuf>,
    /// `scenarios_dir` as configured.
    pub scenarios_dir: Option<PathBuf>,
    /// How much the log records.
    pub log_level: tracing::Level,
    /// Where the log goes: `--log-file`, else `log_file`; no log without one.
    pub log_file: Option<PathBuf>,
    /// `log_file` as the config file has it, which saving writes back (never the flag's).
    pub configured_log_file: Option<PathBuf>,
    /// Where the Settings screen saves; `None` with `--no-config`: nothing is saved.
    pub config_path: Option<PathBuf>,
    /// Where the keybinds came from (or would, when there is no file).
    pub keybinds_path: PathBuf,
    /// The key map.
    pub keybinds: Keybinds,
    /// The default locations of files and directories.
    pub locations: Locations,
}

impl Default for Settings {
    /// The built-in defaults; no config file and no default locations, so nothing is
    /// saved or listed until [`Settings::load`] says where.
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
            config_path: None,
            keybinds_path: PathBuf::new(),
            keybinds: Keybinds::default_map(),
            locations: Locations::default(),
        }
    }
}

impl Settings {
    /// Reads the config and keybinds files the command line names (or those at the
    /// default `locations`) and resolves the settings.
    ///
    /// # Errors
    ///
    /// [`AppError::Read`] when a file the player named is missing or a file can't be
    /// read; [`AppError::Config`] or [`AppError::Keybinds`] when one is wrong.
    pub fn load(cli: &Cli, locations: Locations) -> Result<Self, AppError> {
        let (config_path, file) =
            config::load(cli.no_config, cli.config.as_deref(), &locations.config)?;
        let keybinds_path = cli
            .keybinds
            .clone()
            .unwrap_or_else(|| locations.keybinds.clone());
        let keybinds = Keybinds::load(&keybinds_path, cli.keybinds.is_some())?;
        Self::resolve(
            cli,
            &file,
            Sources {
                config_path,
                keybinds_path,
                keybinds,
                locations,
            },
        )
    }

    /// Merges `cli` and `file` over the defaults: a flag overrides its key, a key its
    /// default.
    ///
    /// # Errors
    ///
    /// [`AppError::Config`] when the file names a rules profile this build doesn't have.
    pub fn resolve(cli: &Cli, file: &FileConfig, sources: Sources) -> Result<Self, AppError> {
        let defaults = Self::default();
        if let Some(profile) = file.rules_profile {
            RulesRegistry::get(profile).map_err(|err| AppError::Config {
                path: sources.config_path.clone().unwrap_or_default(),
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
                let home = sources.locations.home.as_deref();
                file.log_file.as_deref().map(|path| expand_home(path, home))
            }),
            configured_log_file: file.log_file.clone(),
            config_path: sources.config_path,
            keybinds_path: sources.keybinds_path,
            keybinds: sources.keybinds,
            locations: sources.locations,
        })
    }

    /// The pacing for new matches, each value snapped to a preset.
    pub fn timers(&self) -> rrmj_app::Timers {
        rrmj_app::Timers::new(
            self.cpu_step_delay_ms,
            self.turn_timer_ms,
            self.response_timer_ms,
        )
    }

    /// Where recordings are: `recordings_dir` (a leading `~` the home directory), or the
    /// default location.
    pub fn resolved_recordings_dir(&self) -> PathBuf {
        self.configured_dir(self.recordings_dir.as_deref(), &self.locations.recordings)
    }

    /// Where scenario packs are: `scenarios_dir` (a leading `~` the home directory), or the
    /// default location.
    pub fn resolved_scenarios_dir(&self) -> PathBuf {
        self.configured_dir(self.scenarios_dir.as_deref(), &self.locations.scenarios)
    }

    fn configured_dir(&self, configured: Option<&Path>, default: &Path) -> PathBuf {
        configured.map_or_else(
            || default.to_path_buf(),
            |dir| expand_home(dir, self.locations.home.as_deref()),
        )
    }

    pub fn rules_config(&self) -> RulesConfig {
        RulesConfig::default_for(self.rules_profile)
    }

    /// Writes the settings the Settings screen changes, and the data directories, to the
    /// config file: every key [`FileConfig`] reads. With `--no-config`, nothing.
    ///
    /// # Errors
    ///
    /// [`AppError::App`] when the file can't be written, [`AppError::Config`] when the
    /// settings can't be serialized.
    pub fn save_config(&self) -> Result<(), AppError> {
        let Some(path) = &self.config_path else {
            return Ok(());
        };
        let failed = |detail: String| AppError::Config {
            path: path.clone(),
            detail,
        };
        let body = self.to_toml().map_err(|err| failed(err.to_string()))?;
        Ok(rrmj_app::files::write_text(path, &body)?)
    }

    fn to_toml(&self) -> Result<String, toml::ser::Error> {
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
        Ok(format!(
            "# rrmj-ratatui settings: see examples/config.toml for every key.\n\n{}",
            toml::to_string(&saved)?
        ))
    }
}

/// The keys the config file is written with; unset directories are left out.
#[derive(serde::Serialize)]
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

/// Where the settings came from: the config file (if any), the keybinds and the default
/// locations.
#[derive(Debug, Clone)]
pub struct Sources {
    /// The config file; `None` with `--no-config`.
    pub config_path: Option<PathBuf>,
    /// The keybinds file.
    pub keybinds_path: PathBuf,
    /// The key map read from it.
    pub keybinds: Keybinds,
    /// The default locations.
    pub locations: Locations,
}
