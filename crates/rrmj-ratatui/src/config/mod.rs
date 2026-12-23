//! The config file (`config.toml`): found, read and deserialized into [`FileConfig`], every
//! key optional and an unknown key an error that names it. No precedence here: `settings/`
//! merges the file with the command line and the defaults (docs/ARCHITECTURE.md §3).

mod paths;

#[cfg(test)]
mod tests;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use rrmj_app::prefs::{CPU_PRESETS_MS, RESPONSE_PRESETS_MS, TURN_PRESETS_MS};
use rrmj_core::ai::Difficulty;
use rrmj_core::rules::RulesProfileId;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer};

use crate::error::AppError;

pub use paths::Locations;

/// What `config.toml` says: only the keys present in the file are set.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileConfig {
    /// `language`: one the assets have.
    pub language: Option<String>,
    /// `theme`: a palette's id; an unknown one falls back to the default.
    pub theme: Option<String>,
    /// `rules_profile`: the rules for new matches.
    #[serde(default, deserialize_with = "rules_profile")]
    pub rules_profile: Option<RulesProfileId>,
    /// `default_difficulty`: `easy`, `medium` or `hard`.
    #[serde(default, deserialize_with = "difficulty")]
    pub default_difficulty: Option<Difficulty>,
    /// `human_seat`: 0–3.
    #[serde(default, deserialize_with = "seat")]
    pub human_seat: Option<usize>,
    /// `cpu_step_delay_ms`: one of the presets.
    #[serde(default, deserialize_with = "cpu")]
    pub cpu_step_delay_ms: Option<u64>,
    /// `turn_timer_ms`: one of the presets.
    #[serde(default, deserialize_with = "turn")]
    pub turn_timer_ms: Option<u64>,
    /// `response_timer_ms`, one of the presets; `reaction_pass_delay_ms` before 0.1.
    #[serde(
        default,
        alias = "reaction_pass_delay_ms",
        deserialize_with = "response"
    )]
    pub response_timer_ms: Option<u64>,
    /// `recordings_dir`; `saves_dir` before 0.1.
    #[serde(alias = "saves_dir")]
    pub recordings_dir: Option<PathBuf>,
    /// `scenarios_dir`.
    pub scenarios_dir: Option<PathBuf>,
    /// `log_level`: `error`, `warn`, `info`, `debug` or `trace`.
    #[serde(default, deserialize_with = "log_level")]
    pub log_level: Option<tracing::Level>,
    /// `log_file`: where the log goes; no log without one.
    pub log_file: Option<PathBuf>,
}

impl FileConfig {
    /// Reads `path`; `None` when there is no file there.
    ///
    /// # Errors
    ///
    /// [`AppError::Read`] when the file can't be read; [`AppError::Config`] when it isn't
    /// valid TOML, has a key this version doesn't know, or a value out of range.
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

    /// Reads `path`, which must exist (a path the player named).
    ///
    /// # Errors
    ///
    /// As [`FileConfig::read_optional`], and [`AppError::Read`] when there is no file.
    pub fn read_required(path: &Path) -> Result<Self, AppError> {
        let text = fs::read_to_string(path).map_err(|source| AppError::Read {
            path: path.to_path_buf(),
            source,
        })?;
        Self::parse(&text, path)
    }

    /// Parses the text of the file at `path` (named in errors).
    ///
    /// # Errors
    ///
    /// [`AppError::Config`], naming the line and the key or value that is wrong.
    pub fn parse(text: &str, path: &Path) -> Result<Self, AppError> {
        toml::from_str(text).map_err(|err| AppError::Config {
            path: path.to_path_buf(),
            detail: toml_detail(text, &err),
        })
    }
}

/// The config to use and where it lives: none with `--no-config`; the file `--config`
/// names, which must exist; otherwise the default location's, if there is one.
///
/// # Errors
///
/// As [`FileConfig::read_required`] and [`FileConfig::read_optional`].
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

/// A TOML error on one line: `line 3: unknown field ...`.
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

fn rules_profile<'de, D: Deserializer<'de>>(d: D) -> Result<Option<RulesProfileId>, D::Error> {
    let name = String::deserialize(d)?;
    RulesProfileId::parse(&name)
        .map(Some)
        .map_err(|detail| D::Error::custom(format!("rules_profile: {detail}")))
}

fn difficulty<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Difficulty>, D::Error> {
    let name = String::deserialize(d)?;
    parse_difficulty(&name)
        .map(Some)
        .map_err(|detail| D::Error::custom(format!("default_difficulty: {detail}")))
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
    let presets: Vec<String> = presets.iter().map(ToString::to_string).collect();
    let presets = presets.join(", ");
    Err(D::Error::custom(format!(
        "{key}: {ms} is not one of {presets}"
    )))
}

fn log_level<'de, D: Deserializer<'de>>(d: D) -> Result<Option<tracing::Level>, D::Error> {
    let name = String::deserialize(d)?;
    parse_log_level(&name)
        .map(Some)
        .map_err(|detail| D::Error::custom(format!("log_level: {detail}")))
}

/// `error`, `warn`, `info`, `debug` or `trace`, in any case.
///
/// # Errors
///
/// A message naming the value and the ones expected.
pub fn parse_log_level(name: &str) -> Result<tracing::Level, String> {
    match name.to_ascii_lowercase().as_str() {
        "error" => Ok(tracing::Level::ERROR),
        "warn" => Ok(tracing::Level::WARN),
        "info" => Ok(tracing::Level::INFO),
        "debug" => Ok(tracing::Level::DEBUG),
        "trace" => Ok(tracing::Level::TRACE),
        other => Err(format!(
            "unknown level '{other}' (expected error, warn, info, debug, or trace)"
        )),
    }
}

/// `easy`, `medium` or `hard`, in any case.
///
/// # Errors
///
/// A message naming the value and the ones expected.
pub fn parse_difficulty(name: &str) -> Result<Difficulty, String> {
    match name.to_ascii_lowercase().as_str() {
        "easy" => Ok(Difficulty::Easy),
        "medium" => Ok(Difficulty::Medium),
        "hard" => Ok(Difficulty::Hard),
        other => Err(format!(
            "unknown difficulty '{other}' (expected easy, medium, or hard)"
        )),
    }
}

/// A difficulty's name in the config.
pub fn difficulty_name(d: Difficulty) -> &'static str {
    match d {
        Difficulty::Easy => "easy",
        Difficulty::Medium => "medium",
        Difficulty::Hard => "hard",
    }
}
