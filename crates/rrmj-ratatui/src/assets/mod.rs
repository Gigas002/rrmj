//! Loads the assets once, before the screen, so whatever is wrong with them is an error like
//! the config's. `rrmj-assets` finds and reads them.

use rrmj_assets::{Assets, Error};

use crate::error::AppError;
use crate::settings::Settings;

#[cfg(test)]
mod tests;

/// Installs the texts of the settings' language.
///
/// # Errors
///
/// [`AppError::NoAssets`] when there is no assets folder; [`AppError::Config`] when the
/// config names a language they lack; [`AppError::Assets`] when a file is wrong.
pub fn load(settings: &Settings) -> Result<(), AppError> {
    rrmj_i18n::install(texts(settings)?);
    Ok(())
}

fn texts(settings: &Settings) -> Result<rrmj_i18n::Texts, AppError> {
    let assets = Assets::find(settings.assets.as_deref()).map_err(|err| match err {
        Error::NotFound(path) => AppError::NoAssets(path),
        err => AppError::Assets(err),
    })?;
    let texts = assets.texts(&settings.language);
    texts.map_err(|err| match (err, &settings.config_path) {
        (err @ Error::NoLanguage { .. }, Some(path)) => AppError::Config {
            path: path.clone(),
            detail: format!("language: {err}"),
        },
        (err, _) => AppError::Assets(err),
    })
}
