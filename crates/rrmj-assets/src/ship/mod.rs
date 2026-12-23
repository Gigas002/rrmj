//! Writes the assets a release ships: the files a game reads, and nothing else.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::assets::list;
use crate::check::files;
use crate::{Assets, Error, LanguageReport, check};

#[cfg(test)]
mod tests;

/// Checks `assets` and copies its files into `out`, a folder that is empty or isn't there
/// yet. Gives what [`check`] found.
///
/// # Errors
///
/// Those of [`check`], and then nothing is written; [`Error::NotEmpty`], and
/// [`Error::Write`] for a file or folder that can't be written.
pub fn ship(assets: &Assets, out: &Path) -> Result<Vec<LanguageReport>, Vec<Error>> {
    let reports = check(assets)?;
    copy(assets, out).map_err(|error| vec![error])?;
    Ok(reports)
}

fn copy(assets: &Assets, out: &Path) -> Result<(), Error> {
    let failed = |path: &Path| {
        let path = path.to_owned();
        move |source: io::Error| Error::Write { path, source }
    };
    if out.is_dir() && !list(out)?.is_empty() {
        return Err(Error::NotEmpty(out.to_owned()));
    }
    let files: Vec<PathBuf> = files(assets)?;
    for from in files {
        // Every file is listed from the folder, so it is under it.
        let to = out.join(from.strip_prefix(assets.dir()).unwrap_or(&from));
        if let Some(folder) = to.parent() {
            fs::create_dir_all(folder).map_err(failed(folder))?;
        }
        fs::copy(&from, &to).map_err(failed(&to))?;
    }
    Ok(())
}
