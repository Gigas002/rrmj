//! Shared `config.toml` and Bevy-specific `bevy.toml` discovery and parsing, with
//! `#[serde(deny_unknown_fields)]` and errors naming the file, line, and key.

#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use rrmj_app::prefs::{CPU_PRESETS_MS, RESPONSE_PRESETS_MS, TURN_PRESETS_MS};
use rrmj_core::ai::Difficulty;
use rrmj_core::rules::RulesProfileId;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};

use crate::error::AppError;

/// Default config and data paths under `$XDG_CONFIG_HOME/rrmj` and `$XDG_DATA_HOME/rrmj`,
/// shared with `rrmj-ratatui`. Found once in `run` and passed down so tests stay isolated.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Locations {
    /// Shared `config.toml`.
    pub config: PathBuf,
    /// Bevy GUI preferences (`bevy.toml`).
    pub gui_config: PathBuf,
    /// Recordings directory (`recordings/`).
    pub recordings: PathBuf,
    /// Scenarios directory (`scenarios/`).
    pub scenarios: PathBuf,
    /// User asset packs directory (`packs/`).
    pub packs: PathBuf,
    /// Value of `HOME` for expanding `~`.
    pub home: Option<PathBuf>,
}

impl Locations {
    /// Locations under explicit `config_dir` and `data_dir` (for tests).
    pub fn in_dirs(config_dir: &Path, data_dir: &Path) -> Self {
        Self {
            config: config_dir.join("config.toml"),
            gui_config: config_dir.join("bevy.toml"),
            recordings: data_dir.join("recordings"),
            scenarios: data_dir.join("scenarios"),
            packs: data_dir.join("packs"),
            home: None,
        }
    }

    /// Locations from `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, and `HOME`.
    pub fn from_env() -> Self {
        Self {
            home: std::env::var_os("HOME").map(PathBuf::from),
            ..Self::in_dirs(&config_dir(), &data_dir())
        }
    }
}

fn config_dir() -> PathBuf {
    base_dir(std::env::var_os("XDG_CONFIG_HOME"), || {
        home().join(".config")
    })
}

fn data_dir() -> PathBuf {
    base_dir(std::env::var_os("XDG_DATA_HOME"), || {
        home().join(".local").join("share")
    })
}

fn base_dir(named: Option<OsString>, default: impl FnOnce() -> PathBuf) -> PathBuf {
    named
        .map(PathBuf::from)
        .filter(|dir| dir.is_absolute())
        .unwrap_or_else(default)
        .join("rrmj")
}

fn home() -> PathBuf {
    std::env::var_os("HOME").map_or_else(|| PathBuf::from("."), PathBuf::from)
}

/// Shared keys read from `~/.config/rrmj/config.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileConfig {
    /// `language`: locale folder name under `assets/locales/`.
    pub language: Option<String>,
    /// `theme`: terminal palette name (preserved on save).
    pub theme: Option<String>,
    /// `rules_profile`: ruleset for new matches.
    #[serde(default, deserialize_with = "rules_profile")]
    pub rules_profile: Option<RulesProfileId>,
    /// `default_difficulty`: `easy`, `medium`, or `hard`.
    #[serde(default, deserialize_with = "difficulty")]
    pub default_difficulty: Option<Difficulty>,
    /// `human_seat`: 0–3.
    #[serde(default, deserialize_with = "seat")]
    pub human_seat: Option<usize>,
    /// `cpu_step_delay_ms`: preset in milliseconds.
    #[serde(default, deserialize_with = "cpu")]
    pub cpu_step_delay_ms: Option<u64>,
    /// `turn_timer_ms`: preset in milliseconds.
    #[serde(default, deserialize_with = "turn")]
    pub turn_timer_ms: Option<u64>,
    /// `response_timer_ms`: preset in milliseconds (legacy alias `reaction_pass_delay_ms`).
    #[serde(
        default,
        alias = "reaction_pass_delay_ms",
        deserialize_with = "response"
    )]
    pub response_timer_ms: Option<u64>,
    /// `recordings_dir` (legacy alias `saves_dir`).
    #[serde(alias = "saves_dir")]
    pub recordings_dir: Option<PathBuf>,
    /// `scenarios_dir`.
    pub scenarios_dir: Option<PathBuf>,
    /// `log_level`: `error`, `warn`, `info`, `debug`, or `trace`.
    #[serde(default, deserialize_with = "log_level")]
    pub log_level: Option<tracing::Level>,
    /// `log_file`.
    pub log_file: Option<PathBuf>,
}

/// Bevy-specific preferences stored in `~/.config/rrmj/bevy.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GuiConfig {
    /// Active user asset pack name or path (optional).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pack: Option<String>,
    /// Reduce animation / hover transitions.
    pub reduced_motion: bool,
}

impl FileConfig {
    /// Reads `path`, returning `None` if absent.
    ///
    /// # Errors
    ///
    /// [`AppError::Read`] or [`AppError::Config`].
    pub fn read_optional(path: &Path) -> Result<Option<Self>, AppError> {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(source) => {
                return Err(AppError::Read {
                    path: path.to_path_buf(),
                    source,
                });
            }
        };
        Self::parse(&text, path).map(Some)
    }

    /// Reads `path`, which must exist.
    ///
    /// # Errors
    ///
    /// [`AppError::Read`] or [`AppError::Config`].
    pub fn read_required(path: &Path) -> Result<Self, AppError> {
        let text = fs::read_to_string(path).map_err(|source| AppError::Read {
            path: path.to_path_buf(),
            source,
        })?;
        Self::parse(&text, path)
    }

    /// Parses TOML config text, naming `path` and line number in errors.
    ///
    /// # Errors
    ///
    /// [`AppError::Config`].
    pub fn parse(text: &str, path: &Path) -> Result<Self, AppError> {
        toml::from_str(text).map_err(|err| AppError::Config {
            path: path.to_path_buf(),
            detail: toml_detail(text, &err),
        })
    }
}

impl GuiConfig {
    /// Reads optional `bevy.toml`, returning `Default` when missing.
    ///
    /// # Errors
    ///
    /// [`AppError::Read`] or [`AppError::Config`].
    pub fn read_optional(path: &Path) -> Result<Self, AppError> {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(source) => {
                return Err(AppError::Read {
                    path: path.to_path_buf(),
                    source,
                });
            }
        };
        toml::from_str(&text).map_err(|err| AppError::Config {
            path: path.to_path_buf(),
            detail: toml_detail(&text, &err),
        })
    }
}

/// Loads `config.toml` according to `--no-config`, `--config`, or default path.
///
/// # Errors
///
/// [`AppError::Read`] or [`AppError::Config`].
pub fn load(
    no_config: bool,
    named: Option<&Path>,
    default: &Path,
) -> Result<(Option<PathBuf>, FileConfig), AppError> {
    if no_config {
        return Ok((None, FileConfig::default()));
    }
    if let Some(path) = named {
        return Ok((Some(path.to_path_buf()), FileConfig::read_required(path)?));
    }
    let file = FileConfig::read_optional(default)?.unwrap_or_default();
    Ok((Some(default.to_path_buf()), file))
}

/// Formats a TOML error on one line with its 1-based line number.
pub fn toml_detail(text: &str, err: &toml::de::Error) -> String {
    let message = err.message().trim_end_matches('\n').replace('\n', "; ");
    match err.span() {
        Some(span) => {
            let line = text[..span.start.min(text.len())].matches('\n').count() + 1;
            format!("line {line}: {message}")
        }
        None => message,
    }
}

/// Difficulty key name written to `config.toml`.
pub fn difficulty_name(d: Difficulty) -> &'static str {
    match d {
        Difficulty::Easy => "easy",
        Difficulty::Medium => "medium",
        Difficulty::Hard => "hard",
    }
}

/// Expands a leading `~` or `~/` using `home`.
pub fn expand_home(path: &Path, home: Option<&Path>) -> PathBuf {
    let Some(home) = home else {
        return path.to_path_buf();
    };
    let text = path.to_string_lossy();
    if text == "~" {
        return home.to_path_buf();
    }
    if let Some(rest) = text.strip_prefix("~/") {
        return home.join(rest);
    }
    path.to_path_buf()
}

fn rules_profile<'de, D: Deserializer<'de>>(d: D) -> Result<Option<RulesProfileId>, D::Error> {
    let name = String::deserialize(d)?;
    RulesProfileId::parse(&name)
        .map(Some)
        .map_err(|detail| D::Error::custom(format!("rules_profile: {detail}")))
}

fn difficulty<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Difficulty>, D::Error> {
    let name = String::deserialize(d)?;
    match name.to_ascii_lowercase().as_str() {
        "easy" => Ok(Some(Difficulty::Easy)),
        "medium" => Ok(Some(Difficulty::Medium)),
        "hard" => Ok(Some(Difficulty::Hard)),
        other => Err(D::Error::custom(format!(
            "default_difficulty: unknown difficulty '{other}' (expected easy, medium, or hard)"
        ))),
    }
}

fn seat<'de, D: Deserializer<'de>>(d: D) -> Result<Option<usize>, D::Error> {
    let seat = i64::deserialize(d)?;
    match usize::try_from(seat) {
        Ok(seat) if seat <= 3 => Ok(Some(seat)),
        _ => Err(D::Error::custom(format!(
            "human_seat: {seat} is not a seat (0-3)"
        ))),
    }
}

fn cpu<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u64>, D::Error> {
    preset(d, "cpu_step_delay_ms", CPU_PRESETS_MS)
}

fn turn<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u64>, D::Error> {
    preset(d, "turn_timer_ms", TURN_PRESETS_MS)
}

fn response<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u64>, D::Error> {
    preset(d, "response_timer_ms", RESPONSE_PRESETS_MS)
}

fn preset<'de, D: Deserializer<'de>>(
    d: D,
    key: &str,
    presets: &[u64],
) -> Result<Option<u64>, D::Error> {
    let ms = u64::deserialize(d)?;
    if presets.contains(&ms) {
        return Ok(Some(ms));
    }
    let list: Vec<String> = presets.iter().map(ToString::to_string).collect();
    Err(D::Error::custom(format!(
        "{key}: {ms} is not one of {}",
        list.join(", ")
    )))
}

fn log_level<'de, D: Deserializer<'de>>(d: D) -> Result<Option<tracing::Level>, D::Error> {
    let name = String::deserialize(d)?;
    match name.to_ascii_lowercase().as_str() {
        "error" => Ok(Some(tracing::Level::ERROR)),
        "warn" => Ok(Some(tracing::Level::WARN)),
        "info" => Ok(Some(tracing::Level::INFO)),
        "debug" => Ok(Some(tracing::Level::DEBUG)),
        "trace" => Ok(Some(tracing::Level::TRACE)),
        other => Err(D::Error::custom(format!(
            "log_level: unknown level '{other}'"
        ))),
    }
}
