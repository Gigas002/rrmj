//! Paths the player types, and the repository's own scenarios for the debug menu.

use std::path::PathBuf;

#[cfg(test)]
mod tests;

/// Expands a leading `~` to the user's home directory.
pub fn resolve_user_path(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix("~/")
        && let Some(home) = home_dir()
    {
        return home.join(rest);
    }
    if path == "~" {
        return home_dir().unwrap_or_else(|| PathBuf::from(path));
    }
    PathBuf::from(path)
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

/// The repository's CI fixtures (`examples/scenarios`): the debug menu and tests only.
#[cfg(any(test, feature = "debug-menu"))]
pub fn bundled_debug_scenarios_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/scenarios")
}
