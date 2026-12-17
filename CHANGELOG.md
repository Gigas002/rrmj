# Changelog

All notable changes to this project will be documented in this file.

## Unreleased

### Added

- Contributor tooling from the rust template: `scripts/gates.sh` runs every check CI runs,
  `scripts/check_crates.py` enforces the crate rules, plus stress, coverage and measurement
  scripts, issue forms and a pull request template.

### Changed

- The recordings' JSON format and their files moved from `rrmj-core` to the new `rrmj-app`
  crate (`rrmj_app::recordings`, `rrmj_app::scenarios`); `GameRecording::to_json`,
  `from_json`, `to_writer` and `from_reader`, and `Error::RecordingIo`, are gone from the
  engine, which no longer depends on `serde_json`.
- The terminal client's binary is now `rrmj-ratatui`, and the rules engine crate is
  `rrmj-core` (they were `rrmj` and `librrmj`). Config and data stay where they were, in
  `~/.config/rrmj/` and `~/.local/share/rrmj/`.
- `config.toml` is checked when read: an unknown key or a value out of range is an error
  naming the file, the line and the key (unknown keys were ignored), and `--config` or
  `--keybinds` naming a missing file is an error (the defaults were used). The keys of
  older versions (`saves_dir`, `reaction_pass_delay_ms`) still read. New `--no-config`
  starts with the built-in defaults and saves nothing.
- Exit code 2 (was 1) for a config or keybinds file that is wrong or can't be read, and
  for running without a terminal, which is now checked before the screen is touched; errors
  print as one line starting with `error: `.

### Fixed

- Leaving the Settings screen no longer drops `recordings_dir` and `scenarios_dir` from
  `config.toml`, and a path containing a quote no longer makes the file unreadable.
- An unknown action in `keybinds.toml` is reported with the file's path (it said
  `<keybinds>`).
