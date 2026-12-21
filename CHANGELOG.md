# Changelog

All notable changes to this project will be documented in this file.

## Unreleased

### Added

- Contributor tooling from the rust template: `scripts/gates.sh` runs every check CI runs,
  `scripts/check_crates.py` enforces the crate rules, plus stress, coverage and measurement
  scripts, issue forms and a pull request template.
- `--log-file PATH` and the `log_file` key: where the log is appended. Without one, nothing
  is logged.
- Every public item of `rrmj-core` is documented.

### Changed

- Tags no longer publish to crates.io for now: a release is on GitHub only.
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
- `log_level` is one of `error`, `warn`, `info`, `debug`, `trace` (it took a filter
  directive), and `RUST_LOG` is no longer read.
- The hints of the menus, of the new-game, seat-picker and Settings dialogs, of the
  table's actions bar and status line, of the replay's status line and event log, and of
  the pause menu, the path prompts, the scores, the recommendations, the hand result, the
  match-over popup and the help name the keys bound in `keybinds.toml` (they always said
  `↑/↓`, `←/→`, `space`, `enter`, `esc`, `m`, `s`, `e`, `tab`), and the lists of saves,
  replays and scenarios show their back key; the quit key now also quits from an empty
  scenario list.

### Fixed

- The help screen names the space key `Space` (it showed a blank where the key should be).
- Leaving the Settings screen no longer drops `recordings_dir` and `scenarios_dir` from
  `config.toml`, and a path containing a quote no longer makes the file unreadable.
- An unknown action in `keybinds.toml` is reported with the file's path (it said
  `<keybinds>`).
- A leading `~` in `recordings_dir`, `scenarios_dir` and `log_file` is the home directory,
  as the example config shows (it made a directory named `~` in the working directory).
- Ctrl-C quits, as the README said: in the terminal's raw mode it was an ordinary key that
  did nothing.
- The log no longer prints over the game: it went to the terminal the game draws on, so a
  failed replay write, or any line at `RUST_LOG=debug`, garbled the screen.
