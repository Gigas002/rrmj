# Changelog

All notable changes to this project will be documented in this file.

## Unreleased

### Added

- Contributor tooling from the rust template: `scripts/gates.sh` runs every check CI runs,
  `scripts/check_crates.py` enforces the crate rules, plus stress, coverage and measurement
  scripts, issue forms and a pull request template.

### Changed

- The terminal client's binary is now `rrmj-ratatui`, and the rules engine crate is
  `rrmj-core` (they were `rrmj` and `librrmj`). Config and data stay where they were, in
  `~/.config/rrmj/` and `~/.local/share/rrmj/`.
