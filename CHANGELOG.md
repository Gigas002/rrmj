# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased]

## [0.1.0] - 2026-12-24

### Added

- Contributor tooling from the rust template: `scripts/gates.sh` runs every check CI runs,
  `scripts/check_crates.py` enforces the crate rules, plus stress, coverage and measurement
  scripts, issue forms and a pull request template.
- `--log-file PATH` and the `log_file` key: where the log is appended. Without one, nothing
  is logged.
- Every public item of `rrmj-core` is documented, and the crate's page has an example.
- Every key can be bound in `keybinds.toml`: scrolling, the replay's and the scenario
  lists' keys joined it, in the sections `overlay`, `replay` and `scenarios`. The help lists
  keys by section, the current screen's first, and scrolls.
- `assets/`: the game's texts and the rules cheatsheet are files it reads when it starts,
  from `--assets DIR` or else `assets/` beside the program. Releases ship the folder, and
  `rrmj-assets check` finds what is wrong in one.
- The game can be translated: a language is a folder of Fluent files in `assets/locales/`,
  chosen by the `language` key. There is English so far; what a translation lacks shows in
  English.
- The table and the replay show `FURITEN` by your score while you can't ron.
- Bevy GUI frontend (`rrmj-bevy`), Traditional Riichi Parlour design system (`rrmj-bevy-ui`),
  and media/pack loader (`rrmj-bevy-infra`): Main Menu with tile showcase, New Game setup,
  Load Save picker (sharing `~/.config/rrmj/config.toml` and `~/.local/share/rrmj/recordings/`
  with `rrmj-ratatui`), Settings (`bevy.toml`), playable Table against CPUs (click or
  keyboard discards, riichi, calls, dora, furiten, timers), and Pause/Save, Hand Result, and
  Match Over overlays.
- Pure-vector SVG mahjong tile set (all 34 faces, 3 red fives, tile back) and default seat
  wind emblems under `assets/media/`, plus extensible user asset packs (`--pack`,
  `~/.local/share/rrmj/packs/<name>/pack.toml`) for custom tiles, table backgrounds, and
  per-seat character portraits (PNG or SVG).
- Isolated headless GUI screenshot verification script (`scripts/verify_gui.py`).
- Live2D Cubism 3/4/5 character support in `rrmj-bevy` (`mocari` pure-Rust runtime and
  CPU mask/blend renderer in `rrmj-bevy-infra`, `CharacterStage`, `SpeechBubble`, and
  `CalloutCutin` in `rrmj-bevy-ui`): animated Live2D host on the Main Menu and enlarged
  per-seat stages (`152×188` / `144×180` / `116×140` at `224×280` raster) on the Table with
  non-repeating organic idle gaze/breathing, distinct per-call Cubism choreography, custom
  `.motion3.json`/`.exp3.json` clips, custom `pack.toml` phrases and optional display font
  (`table.display_font`), pure-vector SVG calligraphy callout banners (`assets/media/callouts/`),
  and unique full-screen arcade cut-in overlays (`CHI!`, `PON!`, `KAN!`, `RIICHI!`, `RON!`,
  `TSUMO!`), plus the `uv` pack helper `scripts/live2d_pack.py` for `shino369/live2d-from-image`.

### Changed

- The Hard CPU is stronger than Medium (they played alike): it keeps dora, folds cheap hands
  against a riichi and doesn't open its hand against one without reaching tenpai.
- CPUs decide about 25 times faster.
- Seats are named by their wind in the hand being played and their place, "South (You)", in
  the table, the results ("Ron from West"), the log and the saves; the final scores are
  ranked.
- The new-game form opens on "Start match", so Enter starts; `>` marks only the line under
  the cursor.
- A `cpu_step_delay_ms`, `turn_timer_ms` or `response_timer_ms` that isn't a preset is an
  error that lists the presets (the default was used without a word).
- Exit code 1 also when the last match's replay can't be written.
- `rrmj-core`: `ScoreDelta`, `Yaku::{Dora, UraDora, AkaDora}`, `Recommendation::ura_dora`, the
  result's wording methods and the empty feature `test-util` are gone; `SeatView` has
  `called_discards`.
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
- **The program needs its `assets/` folder**: without it, it exits with code 2 and says where
  it looked. `cargo install` doesn't install the folder.
- The Easy CPU builds its hand, with many careless discards and few calls (it played at
  random and won one hand in a thousand).
- `rrmj-core`: `Yaku::label`, `Recommendation`'s and `PathDecomposition`'s wording methods and
  `EasyAgent::decide_with_rng` are gone; `ScoringResult` has `yaku_han`, and its `limit` is
  the enum `Limit`.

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
- The player's own hand always shows: on a short terminal it was cut off once the river had
  a line. The tiles are spaced, so a red five reads on its own.
- On a short terminal, long lists scroll with the cursor, dialogs keep their key hints, and
  the replay shows its hand and lets its log be scrolled.
- A key bound to several actions does the same thing on every start.
- Furiten counts every wait, discards that were called, and passing on a win without a yaku.
- Four of a kind no longer counts as two pairs for tenpai.
- A kan robbed for a win (chankan) keeps its tile in the river: the replay of a match that
  ended on one couldn't be opened.
- Recommendations no longer count the ura dora, hidden until the win.
- CPUs don't call into a hand that can't win for want of a yaku, and fold with tiles the
  player in riichi discarded, called since or not.
- A replay that can't be written is reported, and quitting right after a match waits for it.
- A recording without a `recording_id` is saved over its own file.
- The config file is replaced whole or not at all, and a link to it stays a link.
- An empty or relative `XDG_CONFIG_HOME` or `XDG_DATA_HOME` is ignored.
- `scripts/stress.sh` fails when the tests don't build.
- The ways to win name the seat a ron would be from ("Ron from West"), not its number.
- "Press Enter or Esc to return", "press i to import" and "saved when you press Esc" name the
  keys bound.

### Security

- A save or scenario naming a seat past 3, a kakan reaction without its pon, a reaction in a
  phase that has none, a kyoku outside 1-4, or points and sticks no match reaches is
  rejected with an error naming the field. Such a file could crash the game.
- A scenario's `recording_id` can no longer place its replay outside `recordings_dir` or
  over another file there: an id is turned into a plain file name (`../x` saves as `_x`),
  and a replay without a save of its own takes a free name (`-2`, `-3` ...).
- Only regular files of at most 64 MiB are read as recordings: a pipe among the scenarios
  froze the game.
