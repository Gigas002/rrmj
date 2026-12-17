//! Paths the player types, and the repository's own scenarios for the debug menu.

use std::path::{Path, PathBuf};

#[cfg(test)]
mod tests;

/// `path` as typed, a leading `~` expanded to `home` when there is one.
pub fn resolve_user_path(path: &str, home: Option<&Path>) -> PathBuf {
    match (path.strip_prefix('~'), home) {
        (Some(""), Some(home)) => home.to_path_buf(),
        (Some(rest), Some(home)) if rest.starts_with('/') => home.join(&rest[1..]),
        _ => PathBuf::from(path),
    }
}

/// The repository's CI fixtures (`examples/scenarios`): the debug menu and tests only.
#[cfg(any(test, feature = "debug-menu"))]
pub fn bundled_debug_scenarios_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/scenarios")
}
