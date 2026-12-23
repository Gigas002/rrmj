//! Text files, read and written with care: what is read may come from anyone (a shared
//! scenario pack), and what is written replaces a file the player would miss.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use crate::error::Error;

#[cfg(test)]
mod tests;

/// The largest file read. A long match's recording is about a hundredth of it.
pub const MAX_BYTES: u64 = 64 * 1024 * 1024;

/// The text of the file at `path`: a regular file (reading a pipe or a device could wait
/// forever) of at most [`MAX_BYTES`].
///
/// # Errors
///
/// [`Error::Read`], also when it is no regular file, too large, or not UTF-8.
pub fn read_text(path: &Path) -> Result<String, Error> {
    read_at_most(path, MAX_BYTES).map_err(|source| Error::Read {
        path: path.to_path_buf(),
        source,
    })
}

fn read_at_most(path: &Path, max: u64) -> io::Result<String> {
    if !fs::metadata(path)?.is_file() {
        return Err(io::Error::other("not a regular file"));
    }
    let mut text = String::new();
    let read = File::open(path)?.take(max + 1).read_to_string(&mut text)?;
    if u64::try_from(read).is_ok_and(|read| read > max) {
        let mib = max / (1024 * 1024);
        return Err(io::Error::other(format!("larger than {mib} MiB")));
    }
    Ok(text)
}

/// Writes `text` to `path`, creating its directory: to a temporary file beside it, which
/// then takes its place, so a crash or a full disk leaves the old file whole. A symbolic
/// link stays one: the file it points to is replaced.
///
/// # Errors
///
/// [`Error::Write`] naming the directory or file that failed.
pub fn write_text(path: &Path, text: &str) -> Result<(), Error> {
    let write_error = |path: &Path| {
        let path = path.to_path_buf();
        move |source| Error::Write { path, source }
    };
    let parent = path.parent().filter(|dir| !dir.as_os_str().is_empty());
    if let Some(parent) = parent {
        fs::create_dir_all(parent).map_err(write_error(parent))?;
    }
    let target = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let mut tmp = target.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    let written = File::create(&tmp).and_then(|mut file| {
        file.write_all(text.as_bytes())?;
        file.sync_all()
    });
    if let Err(source) = written {
        // What got written is of no use to anyone, and the disk may be full.
        let _ = fs::remove_file(&tmp);
        return Err(write_error(&tmp)(source));
    }
    fs::rename(&tmp, &target).map_err(write_error(path))
}
