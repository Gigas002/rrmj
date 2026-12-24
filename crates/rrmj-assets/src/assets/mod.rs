//! The assets folder: where it is, and what is read from it.

use std::fs;
use std::path::{Path, PathBuf};

use rrmj_i18n::{SOURCE_LANGUAGE, Texts};

use crate::{Cheatsheet, Error, cheatsheet};

#[cfg(test)]
pub(crate) mod tests;

/// The folder's name beside the program.
const NAME: &str = "assets";

/// An assets folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assets {
    dir: PathBuf,
}

impl Assets {
    /// The folder `named` (by `--assets`), or else `assets/` beside the program.
    ///
    /// # Errors
    ///
    /// [`Error::NotFound`] naming where it looked, [`Error::NoProgram`] when the system
    /// doesn't say where the program is.
    pub fn find(named: Option<&Path>) -> Result<Self, Error> {
        match named {
            Some(dir) => Self::open(dir),
            None => Self::beside(&std::env::current_exe().map_err(Error::NoProgram)?),
        }
    }

    /// `assets/` beside the file `program`.
    fn beside(program: &Path) -> Result<Self, Error> {
        Self::open(&program.with_file_name(NAME))
    }

    /// The folder `dir`.
    ///
    /// # Errors
    ///
    /// [`Error::NotFound`] when there is no folder there.
    pub fn open(dir: &Path) -> Result<Self, Error> {
        if dir.is_dir() {
            Ok(Self {
                dir: dir.to_owned(),
            })
        } else {
            Err(Error::NotFound(dir.to_owned()))
        }
    }

    /// The folder.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Where the languages are.
    fn locales(&self) -> PathBuf {
        self.dir.join("locales")
    }

    /// The languages there are texts in, by name.
    ///
    /// # Errors
    ///
    /// [`Error::Read`] when they can't be listed.
    pub fn languages(&self) -> Result<Vec<String>, Error> {
        let folders = list(&self.locales())?.into_iter();
        let folders = folders.filter(|path| path.is_dir());
        Ok(folders
            .filter_map(|path| Some(path.file_name()?.to_str()?.to_owned()))
            .collect())
    }

    /// Refuses a `language` there are no texts in. Only a name on the list may be made part
    /// of a path.
    fn known(&self, language: &str) -> Result<(), Error> {
        let available = self.languages()?;
        if !available.iter().any(|name| name == language) {
            return Err(Error::NoLanguage {
                language: language.to_owned(),
                dir: self.locales(),
                available,
            });
        }
        Ok(())
    }

    /// The Fluent files of `language`, by name.
    ///
    /// # Errors
    ///
    /// [`Error::NoLanguage`] for one that isn't there, [`Error::Read`].
    pub(crate) fn text_files(&self, language: &str) -> Result<Vec<PathBuf>, Error> {
        self.known(language)?;
        let mut files = list(&self.locales().join(language))?;
        files.retain(|path| path.extension().is_some_and(|extension| extension == "ftl"));
        Ok(files)
    }

    /// The texts of `language` alone.
    ///
    /// # Errors
    ///
    /// Those of [`Assets::texts`].
    pub(crate) fn own_texts(&self, language: &str) -> Result<Texts, Error> {
        let files = self.text_files(language)?.into_iter().map(|path| {
            let text = read(&path)?;
            Ok((path.display().to_string(), text))
        });
        let files = files.collect::<Result<Vec<_>, Error>>()?;
        Ok(Texts::parse(language, &files)?)
    }

    /// The texts of `language`, with English behind them for those it lacks.
    ///
    /// # Errors
    ///
    /// [`Error::NoLanguage`] for one that isn't there, which lists those that are;
    /// [`Error::Read`] and [`Error::Texts`] for a file that can't be read or is wrong.
    pub fn texts(&self, language: &str) -> Result<Texts, Error> {
        let texts = self.own_texts(language)?;
        if language == SOURCE_LANGUAGE {
            return Ok(texts);
        }
        Ok(texts.with_fallback(self.own_texts(SOURCE_LANGUAGE)?))
    }

    /// The cheatsheet file of `language`, whether it is there or not.
    pub(crate) fn cheatsheet_file(&self, language: &str) -> PathBuf {
        self.dir.join("cheatsheet").join(format!("{language}.toml"))
    }

    /// The rules cheatsheet in `language`, or in English if it has none.
    ///
    /// # Errors
    ///
    /// [`Error::NoLanguage`] for one there are no texts in; [`Error::Read`] and
    /// [`Error::Cheatsheet`] for a file that can't be read or is wrong.
    pub fn cheatsheet(&self, language: &str) -> Result<Cheatsheet, Error> {
        self.known(language)?;
        let own = self.cheatsheet_file(language);
        let path = if own.exists() {
            own
        } else {
            self.cheatsheet_file(SOURCE_LANGUAGE)
        };
        cheatsheet::parse(&path, &read(&path)?)
    }

    /// Recognized media and pack files under `media/` and `packs/`, if present.
    ///
    /// # Errors
    ///
    /// [`Error::Read`] when a directory can't be listed.
    pub(crate) fn media_files(&self) -> Result<Vec<PathBuf>, Error> {
        let mut found = Vec::new();
        for folder in ["media", "packs"] {
            let dir = self.dir.join(folder);
            if dir.is_dir() && !dir.is_symlink() {
                collect_media(&dir, &mut found)?;
            }
        }
        Ok(found)
    }
}

/// Extensions the GUI media and asset-pack loaders read.
const MEDIA_EXTENSIONS: &[&str] = &["svg", "png", "ogg", "ttf", "otf", "toml", "moc3", "json"];

fn collect_media(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), Error> {
    for path in list(dir)? {
        if path.is_dir() && !path.is_symlink() {
            collect_media(&path, out)?;
        } else if path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| MEDIA_EXTENSIONS.contains(&ext))
        {
            out.push(path);
        }
    }
    Ok(())
}

/// What is in the folder `dir`, by name.
pub(crate) fn list(dir: &Path) -> Result<Vec<PathBuf>, Error> {
    let failed = |source| Error::Read {
        path: dir.to_owned(),
        source,
    };
    let entries = fs::read_dir(dir).map_err(failed)?;
    let paths = entries.map(|entry| entry.map(|entry| entry.path()));
    let mut paths = paths.collect::<Result<Vec<_>, _>>().map_err(failed)?;
    paths.sort();
    Ok(paths)
}

/// The text of the file `path`.
fn read(path: &Path) -> Result<String, Error> {
    fs::read_to_string(path).map_err(|source| Error::Read {
        path: path.to_owned(),
        source,
    })
}
