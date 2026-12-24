//! File-only `tracing` subscriber (docs/ARCHITECTURE.md §5). Without `--log-file` or
//! `log_file`, nothing is logged to stdout or stderr.

#[cfg(test)]
mod tests;

use std::fs::{File, OpenOptions};
use std::sync::Mutex;

use crate::error::AppError;
use crate::settings::Settings;

/// Installs the file subscriber when `settings.log_file` is set; otherwise does nothing.
///
/// # Errors
///
/// [`AppError::LogFile`] if the log file cannot be opened.
pub fn init(settings: &Settings) -> Result<(), AppError> {
    if let Some(file) = open(settings)? {
        let _ = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_max_level(settings.log_level)
            .with_writer(Mutex::new(file))
            .try_init();
    }
    Ok(())
}

/// Opens `settings.log_file` for appending; returns `None` when no log file is configured.
///
/// # Errors
///
/// [`AppError::LogFile`] naming the path on I/O failure.
pub fn open(settings: &Settings) -> Result<Option<File>, AppError> {
    let Some(path) = &settings.log_file else {
        return Ok(None);
    };
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map(Some)
        .map_err(|source| AppError::LogFile {
            path: path.clone(),
            source,
        })
}
