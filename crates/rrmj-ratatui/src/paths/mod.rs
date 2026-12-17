//! Paths the player types, and the repository's own scenarios for the debug menu.

use std::path::{Path, PathBuf};

#[cfg(test)]
mod tests;

/// `path` as typed, a leading `~` expanded to `home` when there is one.
pub fn resolve_user_path(path: &str, home: Option<&Path>) -> PathBuf {
    expand_home(Path::new(path), home)
}

/// `path` with a leading `~` (the whole first component: not `~other`) replaced by `home`
/// when there is one.
pub fn expand_home(path: &Path, home: Option<&Path>) -> PathBuf {
    match (path.strip_prefix("~"), home) {
        (Ok(rest), Some(home)) if rest.as_os_str().is_empty() => home.to_path_buf(),
        (Ok(rest), Some(home)) => home.join(rest),
        _ => path.to_path_buf(),
    }
}

/// The repository's CI fixtures (`examples/scenarios`): the debug menu and tests only.
#[cfg(any(test, feature = "debug-menu"))]
pub fn bundled_debug_scenarios_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/scenarios")
}
