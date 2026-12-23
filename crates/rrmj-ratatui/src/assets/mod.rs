//! Loads the assets once, before the screen, so whatever is wrong with them is an error like
//! the config's. `rrmj-assets` finds and reads them.

use rrmj_assets::{Assets, Cheatsheet, Error};
use rrmj_i18n::Texts;

use crate::error::AppError;
use crate::settings::Settings;

#[cfg(test)]
mod tests;

/// Installs the texts of the settings' language and gives its cheatsheet.
///
/// # Errors
///
/// [`AppError::NoAssets`] when there is no assets folder; [`AppError::Config`] when the
/// config names a language they lack; [`AppError::Assets`] when a file is wrong.
pub fn load(settings: &Settings) -> Result<Cheatsheet, AppError> {
    let (texts, cheatsheet) = read(settings)?;
    rrmj_i18n::install(texts);
    Ok(cheatsheet)
}

fn read(settings: &Settings) -> Result<(Texts, Cheatsheet), AppError> {
    let assets = Assets::find(settings.assets.as_deref()).map_err(|err| match err {
        Error::NotFound(path) => AppError::NoAssets(path),
        err => AppError::Assets(err),
    })?;
    let language = &settings.language;
    let texts = assets.texts(language);
    let read = texts.and_then(|texts| Ok((texts, assets.cheatsheet(language)?)));
    read.map_err(|err| match (err, &settings.config_path) {
        (err @ Error::NoLanguage { .. }, Some(path)) => AppError::Config {
            path: path.clone(),
            detail: format!("language: {err}"),
        },
        (err, _) => AppError::Assets(err),
    })
}
