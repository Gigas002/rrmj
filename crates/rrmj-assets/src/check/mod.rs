//! Reads every asset as a game would and compares the translations with English.

use std::path::{Path, PathBuf};

use rrmj_i18n::{SOURCE_LANGUAGE, Texts};

use crate::assets::list;
use crate::{Assets, Error};

#[cfg(test)]
mod tests;

/// What a language has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageReport {
    /// Its name: `en`.
    pub language: String,
    /// How many of the game's texts it has.
    pub texts: usize,
    /// The keys it lacks, which show in English.
    pub untranslated: Vec<String>,
    /// Whether it has a cheatsheet; without one, the English one shows.
    pub cheatsheet: bool,
}

/// Reads all of `assets`. What each language has, English first; or everything that is wrong:
/// what a game would refuse, a translation of a text that doesn't exist or with an argument
/// it isn't given, and files nothing reads.
///
/// # Errors
///
/// Every [`Error`] found, not only the first.
pub fn check(assets: &Assets) -> Result<Vec<LanguageReport>, Vec<Error>> {
    let mut errors = Vec::new();
    let english = match assets.own_texts(SOURCE_LANGUAGE) {
        Ok(texts) => texts,
        Err(error) => return Err(vec![error]),
    };
    let mut reports = vec![LanguageReport {
        language: SOURCE_LANGUAGE.to_owned(),
        texts: english.messages().len(),
        untranslated: Vec::new(),
        cheatsheet: true,
    }];
    errors.extend(assets.cheatsheet(SOURCE_LANGUAGE).err());
    let languages = assets.languages().unwrap_or_else(|error| {
        errors.push(error);
        Vec::new()
    });
    for language in languages.iter().filter(|name| *name != SOURCE_LANGUAGE) {
        match assets.own_texts(language) {
            Ok(texts) => {
                errors.extend(mistranslated(&texts, &english));
                let own = texts.messages();
                let keys = english.messages().keys();
                reports.push(LanguageReport {
                    language: language.clone(),
                    texts: own.len(),
                    untranslated: keys
                        .filter(|key| !own.contains_key(*key))
                        .cloned()
                        .collect(),
                    cheatsheet: assets.cheatsheet_file(language).exists(),
                });
            }
            Err(error) => errors.push(error),
        }
        if assets.cheatsheet_file(language).exists() {
            errors.extend(assets.cheatsheet(language).err());
        }
    }
    match files(assets) {
        Ok(known) => match stray(assets.dir(), &known) {
            Ok(stray) => errors.extend(stray.into_iter().map(Error::Stray)),
            Err(error) => errors.push(error),
        },
        Err(error) => errors.push(error),
    }
    if errors.is_empty() {
        Ok(reports)
    } else {
        Err(errors)
    }
}

/// Every file a game may read.
pub(crate) fn files(assets: &Assets) -> Result<Vec<PathBuf>, Error> {
    let mut files = Vec::new();
    for language in assets.languages()? {
        files.extend(assets.text_files(&language)?);
        let cheatsheet = assets.cheatsheet_file(&language);
        if cheatsheet.exists() {
            files.push(cheatsheet);
        }
    }
    files.extend(assets.media_files()?);
    Ok(files)
}

/// The messages of `texts` that `english` lacks, and the arguments its text isn't given.
fn mistranslated(texts: &Texts, english: &Texts) -> Vec<Error> {
    let mut errors = Vec::new();
    for (key, message) in texts.messages() {
        let (origin, line) = (message.origin.clone(), message.line);
        let key = key.clone();
        let Some(source) = english.messages().get(&key) else {
            errors.push(Error::UnknownText { origin, line, key });
            continue;
        };
        for argument in message.args.difference(&source.args) {
            errors.push(Error::UnknownArgument {
                origin: origin.clone(),
                line,
                key: key.clone(),
                argument: argument.clone(),
            });
        }
    }
    errors
}

/// The files under `dir` that aren't among `known`.
fn stray(dir: &Path, known: &[PathBuf]) -> Result<Vec<PathBuf>, Error> {
    let mut found = Vec::new();
    for path in list(dir)? {
        // Links to folders are not followed: one could lead back here.
        if path.is_dir() && !path.is_symlink() {
            found.extend(stray(&path, known)?);
        } else if !known.contains(&path) {
            found.push(path);
        }
    }
    Ok(found)
}
