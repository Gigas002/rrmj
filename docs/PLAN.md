# Plan: rrmj

## Goal

Riichi mahjong in Rust for one player against three CPU opponents: a correct, deterministic
rules engine (the standard profile of [RULES.md](RULES.md)), played in a terminal now and in
a GUI later, with saves, replays, scenario packs, hand recommendations and a rules
cheatsheet. Done means: the engine implements every rule RULES.md lists, the audit's
findings are fixed, both frontends share one use-case layer, and a release is tagged.

## Decisions

Asked (2026-12-17, in the QA selector):

- Crate names: `librrmj` becomes `rrmj-core`; the binary `rrmj` becomes `rrmj-ratatui`; a
  new `rrmj-app` holds what every frontend does; design systems are `rrmj-ratatui-ui` and
  later `rrmj-bevy-ui`, in atomic design, every component in a folder of its own.
- Depth: the whole terminal frontend is restructured now (every screen as state + view
  model + view), before the audit resumes.
- Paths: every frontend shares `~/.config/rrmj/` and `~/.local/share/rrmj/`.
- The audit in progress keeps its plan; its final report takes the template's form.

Chosen (details in [DECISIONS.md](DECISIONS.md)): the recordings' JSON format moves to
`rrmj-app`; wording every frontend shows (event and outcome reports, labels) lives in
`rrmj-app`; only `rrmj-core` is published; a fourth gate level builds the engine alone,
minimal; `missing_docs` waited for the engine's API to settle (done in step R.18).

Before the restructure the plan was a list of phases; it is kept whole at
`git show 2b93c77:docs/PLAN.md`, and its shipped phases are summarised in Progress below.

## Interface

**Commands**

```text
rrmj-ratatui [--config PATH | --no-config] [--keybinds PATH] [--assets DIR] [--log-file PATH]   play in the terminal
rrmj-bevy [--config PATH | --no-config] [--assets DIR] [--pack NAME|PATH] [--log-file PATH]     play in the Bevy GUI
```

The log goes to `--log-file` (or `log_file`) only; without one there is no log. A file named by
`--config` or `--keybinds` must exist; the default ones are read if they exist;
`--no-config` reads none, and the Settings screen then saves nothing.

**Config** (`~/.config/rrmj/config.toml`, all optional; `examples/config.toml`). An unknown
key or a value out of range is an error naming the file, line and key. Keys of older
versions still read: `saves_dir` (`recordings_dir`), `reaction_pass_delay_ms`
(`response_timer_ms`).

| Key | Default | Meaning | Flag |
| --- | ------- | ------- | ---- |
| `language` | `"en"` | The texts' language, one of `assets/locales/` | |
| `theme` | `"default"` | Palette: `default`, `high-contrast` | |
| `rules_profile` | `"standard"` | Rules for new games | |
| `default_difficulty` | `"medium"` | CPU strength preset: `easy`, `medium`, `hard` | |
| `human_seat` | `0` | Preferred seat, 0–3 (East, South, West, North) | |
| `cpu_step_delay_ms` | `300` | Pause between CPU decisions (0, 150, 300, 500, 1000, 2000) | |
| `turn_timer_ms` | `30000` | Time to discard (0 = off, 5, 10, 15, 30, 60 s) | |
| `response_timer_ms` | `5000` | Time to answer a discard (0 = off, 1, 3, 5, 10, 15 s) | |
| `recordings_dir` | `~/.local/share/rrmj/recordings` | Saves and replays | |
| `scenarios_dir` | `~/.local/share/rrmj/scenarios` | Scenario packs | |
| `log_level` | `"info"` | How much the log records: `error`, `warn`, `info`, `debug`, `trace` | |
| `log_file` | none: no log | Where the log goes, appended | `--log-file` |

`keybinds.toml` (`examples/keybinds.toml`) maps actions to keys, section by section.

**Output**: the game on the terminal's alternate screen; nothing on stdout; errors on
stderr as one line, `error: ...`. **Exit codes**: 0 on quitting, 1 when the terminal
fails or the last match's replay can't be written; 2 for bad usage: an unknown flag, a
config or keybinds file that is wrong or can't be read, assets that are missing or wrong, and
no terminal.

**Files**: reads the config, the keybinds and the assets (`--assets`, else `assets/` beside the
program); writes the config from the Settings screen;
reads and writes recordings in `recordings_dir` and scenario packs in `scenarios_dir`
([REPLAY.md](REPLAY.md)).

## Architecture

The crates and their rules: [crates/README.md](../crates/README.md). The code follows them
from step R.8 on, with no exceptions; the `crates` gate keeps it so.

| Crate | Module | Responsibility |
| ----- | ------ | -------------- |
| rrmj-core | `tile/` `wall/` `hand/` `action/` `state/` `rules/` `scoring/` `game/` `event/` `agent/` `ai/` `replay/` | The engine ([crates/rrmj-core/README.md](../crates/rrmj-core/README.md)); `replay/` keeps the data model and loses `from_json`/`to_json` |
| rrmj-app | `clock/` | `Clock` port: `SystemClock`, `ManualClock` |
| rrmj-app | `recordings/` | The JSON format and its migrations; the library of saves and replays in a directory: list by status, read, write atomically, write in the background |
| rrmj-app | `scenarios/` | Scenario packs in a directory: list, tags, filter, load from a path, import |
| rrmj-app | `prefs/` | `Timers` (the CPU delay and the two decision timers), their presets, the difficulty cycle |
| rrmj-app | `setup/` | `MatchSetup`: seats, difficulties, timers for a new match |
| rrmj-app | `resume/` | `ResumeSetup`: the seat and timers for a save or scenario |
| rrmj-app | `decision/` | `ActionMenu` (a seat's legal actions, grouped), the forced and timed-out actions, `SeatTimer` |
| rrmj-app | `session/` | `Match`: a match in play: CPU steps paced by the clock, decision timers, forced and timed-out actions, saving, the finished replay |
| rrmj-app | `playback/` | `Playback`: a finished recording stepped through, autoplay on the clock |
| rrmj-app | `text/` | Wording every frontend shows: events, hand outcomes, seat, difficulty and timer labels |
| rrmj-i18n | `texts/` `arg/` `error/` | `Texts`: one language's messages, checked, English behind it; `t!` |
| rrmj-assets | `assets/` `check/` `ship/` | `Assets`: the folder, its languages and texts; everything wrong in it; the files a release ships. The tool `rrmj-assets` |
| rrmj-ratatui-ui | `tokens/` | `Theme` (the palettes) and `Tone`: the one place the look is set |
| rrmj-ratatui-ui | `atoms/` | `tile`, `hint`, `menu_item`, `field`, `badge`, `meter`, `text_input`, `label` |
| rrmj-ratatui-ui | `molecules/` | `dialog`, `flow`, `hints`, `tile_row`, `form`, `scroll_view` |
| rrmj-ratatui | `cli/` `config/` `settings/` `logger/` `assets/` `error/` | Command line, config files, `Settings`, the log file, loading the assets, exit codes |
| rrmj-ratatui | `app/` | Terminal check, setup and restore; the root: routes keys and drawing to the screen on top, acts on their outcomes through the use cases (`menus/`, `play/`, `replay/`, `scenarios/`, `debug/`) |
| rrmj-ratatui | `ui/` | The loop (`Screen`, injected `Clock` and `Events`), `input/` (keys, keybinds) |
| rrmj-ratatui | `screens/` | One folder per screen or overlay below: `mod.rs` + `view_model/` + `view/` |
| rrmj-ratatui | `widgets/` | Domain-aware pieces: `key_hints`, `menu_frame`, `recording_list`, `scenario_list`, `form_dialog`, `tiles`, `playfield`, `seat_panel`, `center_panel`, `action_bar` |
| rrmj-bevy-infra | `manifest/` `packs/` `svg/` `media/` | Media catalog over `assets/media/` + optional user packs (`pack.toml`), SVG-to-Bevy `Image` rasterization (`resvg`), PNG/font loading, per-seat avatar/portrait slot resolution |
| rrmj-bevy-ui | `tokens/` `atoms/` `molecules/` | Traditional Riichi Parlour design system synced with Penpot (`tokens` palette/type/spacing, `atoms` buttons/badges/meters/tiles, `molecules` dialogs/forms/seat cards) |
| rrmj-bevy | `cli/` `config/` `settings/` `logger/` `error/` `screens/` `widgets/` | Bevy GUI binary: shared `config.toml` + `bevy.toml`, Main Menu, New Game, Load Save, playable Table, Pause, Hand Result, Match Over, Settings, over `rrmj-app` unchanged |

**Crate rules**: `rrmj-app` and `rrmj-ratatui-ui` join the workspace (R.4, R.8);
`serde_json` leaves `rrmj-core` (R.4).

**Screens** (ARCHITECTURE.md §4.1). The root screen routes between them: a base screen,
the overlays open over it, and the status line.

```text
main_menu: the start; → new_game, recordings (saves, replays), scenarios (player's, debug), settings, quit
┌ rrmj ──────────────────────────────┐
│        ██████  ██████  ███ ...     │
└────────────────────────────────────┘
┌ Main menu ─────────────────────────┐
│           > Start game             │
│             Load game              │
│             Replays                │
│             Scenarios              │
│             Settings               │
│             Exit                   │
└────────────────────────────────────┘
 ↑/↓ navigate  enter select  h help  ? rules
view model: title, items (label, selected), hints; widgets: menu_frame; design system: menu_item, hints
```

```text
recordings (saves or replays) / scenarios (the player's, or debug's): lists of recordings
or packs; enter → resume (saves, scenarios) or replay; esc → main_menu, on the entry that
opened them; scenarios: f filter by tag, i import a path
┌ Scenarios ─────────────────────────────────┐
│ > [calls] Chi from the left — kamicha only │
│   [yaku] Pinfu ron — ryanmen wait          │
│                                            │
│ [calls] f cycle tag filter  i import       │
└────────────────────────────────────────────┘
view model: title, rows (label, detail, selected) or empty message, filter, hints;
widgets: menu_frame, recording_list, scenario_list; design system: menu_item, hints
```

```text
new_game: seats, difficulties, timers; enter on Start → table
┌ New game setup ─────────────────────┐
│   East: Human                       │
│   South: CPU (Hard)                 │
│ ...                                 │
│   Your seat: East                   │
│   CPU decision delay: 300 ms        │
│   Turn timer: 30 s                  │
│   Call response timer: 5 s          │
│ > Start match                       │
└─────────────────────────────────────┘
view model: seats, rows (label, value, selected), confirm, hints; widgets: form_dialog,
key_hints; design system: dialog, field, form, hints
```

```text
resume: the seat and timers for a save, a scenario or a debug scenario → table
┌ Load game — choose seat ────────────┐
│ Save: Round east · kyoku 2          │
│ Originally played as: South         │
│ Your seat: South (recommended)      │
│ CPU decision delay: 300 ms  ...     │
│ > Load game                         │
└─────────────────────────────────────┘
view model: source, saved seat, rows (no pacing for a debug scenario), confirm label,
hints; widgets: form_dialog, key_hints; design system: dialog, field, form, hints
```

```text
settings: preferences, written to config.toml on esc
┌ Settings ───────────────────────────┐
│ > Theme: Default (dark)             │
│   Rules profile: standard  ...      │
│ Config file: ~/.config/rrmj/...     │
└─────────────────────────────────────┘
view model: rows, paths, hints; widgets: form_dialog, key_hints; design system: dialog,
menu_item, hints
```

```text
table: the match; esc → pause; s scores; e recommendations; hand_result, match_over
┌ North (Across) ─────────────┐
│ 1m 9p E                     │
└ 25000 ──────────────────────┘
┌ West (Left) ┐┌ Table ─────────┐┌ East (Right) ┐
│ ...         ││ East 1 · honba 0│ ...          │
│             ││ Wall ████░ 52   │              │
│             ││ Dora 3m         │              │
└─────────────┘└────────────────┘└──────────────┘
┌ South (You) · dealer ────────┐
│ 3m 9s                        │
│ [5p 5p 5p]                   │
│ 1m 2m 3m 5pr ...             │
└ 25000 ───────────────────────┘
┌ Actions ─────────────────────┐
│ Time left: turn 28s  Riichi (i)  Discard (d)
└──────────────────────────────┘
 Your decision — pick discard   East discarded 9p
(a tall terminal labels the river and the hand; the own hand is the last thing to go)
view model: seats (panel props), center, actions, status; widgets: playfield,
seat_panel, center_panel, action_bar; design system: tile_row, badge, meter, hints
```

```text
overlays on the table: pause (resume, save, main menu, quit), path_prompt (save to /
import from a path), scores, recommendations (scroll), hand_result, match_over
┌ Pause ─────────────┐   ┌ Save game ─────────────────────┐
│ > Resume           │   │ ~/.local/share/rrmj/rec...json │
│   Save game…       │   │ type path  enter save  esc     │
│   Return to menu   │   └────────────────────────────────┘
│   Quit             │
└────────────────────┘
view models: items or text and hints; design system: dialog, menu, text_input, scroll_view
```

```text
replay: a finished match, stepped or autoplayed; tab/1–4 view seat; esc → recordings
┌ Replay ─────────── (the playfield) ┐
Event 12/340 · paused · View East (You) · Discard · title
┌ Replay info ──────┐┌ Event log ──────────┐
│ Seed: 42          ││   11. East drew 3m  │
│ Scores at cursor  ││ > 12. East disc. 9p │
└───────────────────┘└─────────────────────┘
view model: board props, status, info, log rows; widgets: playfield; design system: scroll_view
```

```text
help (h) and rules (?): global overlays; scrollable text
view model: lines with tones; design system: dialog, scroll_view
```

**Features**: `rrmj-core`: `ai`, `serde` (implies `ai`); `rrmj-app`: none
(it needs the engine's `ai` and `serde`); `rrmj-ratatui`: `ai` (default), `debug-menu`.
The frontend's `ai` changes nothing today (AUDIT.md §8).

**Dependencies** (ARCHITECTURE.md §10: current, maintained, justified in DECISIONS.md):

| Crate | Version | For | Instead of |
| ----- | ------- | --- | ---------- |
| `rand` | `0.10` | The seeded wall and AI | `fastrand` |
| `serde`, `serde_json` | `1` | Recordings | TOML, a binary format |
| `thiserror` | `2` | Error enums | hand-written impls |
| `tracing`, `tracing-subscriber` | `0.1`, `0.3` | Logging | `log` |
| `clap` | `4` | The command line | hand-written parsing |
| `toml` | `1` | Config and keybinds | — |
| `ratatui` | `0.30` | The terminal | `cursive`, raw `crossterm` |
| `fluent-bundle` | `0.16` | The texts | `fluent-templates` |
| `bevy` | `0.20` | The GUI frontend, design system, and media loader (`default-features = false`) | `iced`, `egui`, `wgpu` by hand |
| `resvg` | `0.51` | Rasterizing SVG tile and emblem assets to Bevy `Image` at load time | pre-baked PNG files only, third-party `bevy_svg` plugins |
| `mocari` | `0.4` | Pure-Rust Live2D Cubism (`.model3.json`/`.moc3`/`.motion3.json`/`.exp3.json`) runtime and mesh driving | proprietary Live2D Cubism Core C FFI (non-GPL, `unsafe`) |
| `tempfile` | `3` | Tests' directories | fixed `/tmp` paths |

## Risks and unknowns

| Risk | Spike step | Decides |
| ---- | ---------- | ------- |
| The match session's pacing (CPU delay, decision timers) behaves differently on an injected clock than on `Instant` | R.6: port the timer tests to `ManualClock` first | Whether `Match::update(now)` is enough, or the frontend must also tell it when it is paused |
| A strict config (`deny_unknown_fields`) rejects files users have now (legacy keys `saves_dir`, `reaction_pass_delay_ms`) | R.9: keep both as aliases, with a test each | That no existing config breaks |

## Milestones and steps

Each step is one commit that leaves `scripts/gates.sh` green.

### 1–15. Shipped before the restructure

The engine, the AI, the terminal client, recordings, scenarios and the rules reference.
Progress has one line per phase; the old plan has the detail.

### 16. Audit, parts 1–3

Baseline, ruleset correctness, gameplay and match flow: done before the restructure, summed
up in [AUDIT.md](AUDIT.md) §2.

### R. Layered restructure (the rust template's layout)

- [x] R.1 Crates in `crates/` as `rrmj-core` and `rrmj-ratatui`, versions in the
  workspace; test: every gate; done when the binary is `rrmj-ratatui`.
- [x] R.2 The template's rules, agent docs, skills, scripts and CI; crate rules with their
  exceptions; done when `scripts/gates.sh` passes.
- [x] R.3 This plan, in the template's form.
- [x] R.4 `rrmj-app` with `clock/`, `error/`, `recordings/` (the JSON format moved out of
  the engine) and `scenarios/`; the frontend's `save/` and `scenarios/` go; tests:
  round-trips and migrations, listing with a broken file, atomic writes, imports; done when
  `rrmj-app` is in the workspace and `[rrmj-core]` is out of EXCEPTIONS.toml.
- [x] R.5 `rrmj-app`: `prefs/`, `setup/`, `resume/`, `decision/`, `text/` from the frontend's
  `utils/` and `app/`; tests move with them.
- [x] R.6 `rrmj-app`: `session/` (`Match`) from the frontend's `App`: CPU steps, decision
  timers on the clock, forced and timed-out actions, saving, unsaved progress, the
  finished replay; tests on `ManualClock`; done when `App` holds no `Game`.
- [x] R.7 `rrmj-app`: `playback/` from `ReplayReview`, autoplay on the clock.
- [x] R.8 `rrmj-ratatui-ui`: tokens, atoms and molecules, each in its folder with tests on
  a buffer; the frontend's `theme/` and shared widgets go; done when `missing` is empty.
- [x] R.9 Frontend infrastructure: config through `serde` with `deny_unknown_fields`
  (legacy keys as aliases) and `examples/config.toml` tested against the defaults;
  settings resolution; logging to `--log-file` only; `error/` with exit codes (2 for bad
  config and no terminal); slim `main`; tests: precedence, a typo names its key, no
  terminal exits 2.
- [x] R.10 `ui/`: the loop with injected `Clock` and `Events`, `input/` keys and
  keybinds; the root screen routes; test: the loop on scripted keys and a manual clock.
- [x] R.11 Screens `main_menu`, `recordings` (saves, replays), `scenarios` (state, view model,
  view).
- [x] R.12 Screens `new_game`, `resume`, `settings`.
- [x] R.13 Screen `table` and the widgets `playfield`, `seat_panel`, `center_panel`,
  `action_bar`.
- [x] R.14 Overlays `pause`, `path_prompt`, `scores`, `recommendations`, `hand_result`,
  `match_over`.
- [x] R.15 Screen `replay`.
- [x] R.16 Overlays `help` and `rules`; the old `app/` state machine and `draw/` are gone.
- [x] R.17 Integration tests of the binary (no terminal, a bad config, `--help`).
- [x] R.18 Every public item of `rrmj-core` documented; its `missing_docs` allowance goes.
- [x] R.19 Docs pass: README, every crate README, ARCHITECTURE.md §0, REPLAY.md's API
  section; verified by hand in a pseudo-terminal (phase 5 of the workflow).

### 17. Audit, parts 4–11

The AI, robustness, performance, usability, security and docs; the report is
[AUDIT.md](AUDIT.md).

- [x] 17.1 The audit, its fixes and its report.
- [ ] 17.2 What it left open or didn't check (AUDIT.md §8).

### 18. Terminal polish

- [ ] 18.1 Display modes: `text` / `ascii` / `unicode`; `display_mode` in config.
- [ ] 18.2 Table layout: seat geometry, spacing, readable at 80×24, scales up.
- [ ] 18.3 Animations: timing for discards, calls, riichi, draws, wins.
- [ ] 18.4 Theming: hex colours, more tokens, a preview in Settings.
- [ ] 18.5 Rules UI: a richer reference than the overlay (tabs, search).

### 20. Assets and localization

Decided by the user (2026-12-23, in the QA selector): assets stay outside the program, one
crate loads and checks them, Fluent through a `t!` macro, every text of the game with the
engine's names, `language` in the config only ([DECISIONS.md](DECISIONS.md)). It comes
before 18 and 19.

```text
rrmj-ratatui [--assets DIR] ...          the assets: DIR, else assets/ beside the program
rrmj-assets check DIR                    every asset read as the game would; each error named
rrmj-assets build DIR OUT                the same, then the files a release ships, in OUT
assets/locales/<language>/*.ftl          the texts
assets/cheatsheet/<language>.toml        the rules cheatsheet
```

- [x] 20.1 `rrmj-i18n`: Fluent texts, `t!`, one language with English behind it; no IO.
- [x] 20.2 `rrmj-assets`: finds and reads `assets/`; the tool's `check` and `build`.
- [x] 20.3 `--assets` and `language`; the release archive ships `assets/`.
- [x] 20.4 The use cases' texts (`rrmj_app::text`) through `t!`.
- [x] 20.5 The terminal's texts through `t!`; test: every key used exists, none is unused.
- [x] 20.6 The engine's wording (yaku, limits, recommendations) to `rrmj_app::text`.
- [x] 20.7 The rules cheatsheet to `assets/cheatsheet/en.toml`.
- [x] 20.8 From the audit (17.2): Easy builds hands; the table shows furiten.

### 21. Bevy GUI vertical slice

Decided by the user (2026-12-23, in the QA selector): three crates (`rrmj-bevy-ui`,
`rrmj-bevy-infra`, `rrmj-bevy`), Traditional Riichi Parlour aesthetic prototyped in Penpot
(`rrmj` file: `01 Tokens`, `02 Components`, `03 Menu & Dialogs`, `04 Table & Overlays`),
SVG-first tile set (`assets/media/tiles/*.svg`), and extensible user asset packs (custom
tiles, backgrounds, and per-seat portrait/character slots supporting PNG/SVG now and
extensible to animated sprite sheets or Live2D rigs later).

```text
rrmj-bevy [--config PATH | --no-config] [--assets DIR] [--pack NAME|PATH] [--log-file PATH]
assets/media/tiles/*.svg              all 34 tile faces + 3 red fives + tile back
assets/media/seats/*.svg              default East/South/West/North seat emblems
~/.local/share/rrmj/packs/<name>/     optional user asset packs (pack.toml + overrides)
```

- [x] 21.1 Plan, crate rules (`crates/README.md`), and decisions (`docs/DECISIONS.md`).
- [x] 21.2 SVG tile set (all 38 tiles + back) and default seat crests under `assets/media/`,
  recognized, validated, and shipped by `rrmj-assets`.
- [x] 21.3 `rrmj-bevy-infra`: media & pack catalog (`pack.toml` discovery and override
  resolution for tiles, portraits/avatars, backgrounds, fonts), SVG rasterizer (`resvg`)
  and PNG loader into Bevy `Image` handles; headless unit tests.
- [x] 21.4 `rrmj-bevy-ui`: Traditional Riichi Parlour design system (`tokens/`, `atoms/`,
  `molecules/`) synced with Penpot; headless Bevy `MinimalPlugins` tests.
- [x] 21.5 `rrmj-bevy` foundation: CLI, shared `config.toml` + `bevy.toml` settings,
  logging, assets/pack setup, Main Menu, New Game Setup, Load Save, and Settings screens
  (each `mod.rs` + `view_model/` + `view/`) + standalone menu preview example.
- [x] 21.6 `rrmj-bevy` playable Table screen and widgets: 4 seats with optional custom
  avatar/portrait slots, rivers, center compass (round, honba, riichi sticks, wall meter,
  dora indicators), human hand with drawn-tile separation & click/keyboard selection,
  action bar (discards, riichi, chi/pon/kan, ron/tsumo, pass, timers, furiten badge), and
  Overlays (Pause + Save, Hand Result, Match Over).
- [x] 21.7 Headless Bevy gameplay tests + `scripts/verify_gui.py` (isolated headless
  Sway/Xwayland screenshot verification) + manual screenshot inspection.
- [x] 21.8 Docs pass (`README.md`, crate READMEs, asset pack guide) and full gates.

### 22. Live2D character models, rendering, reactions & custom packs

Decided by the user (2026-12-23, in the QA selector): pure-Rust Live2D Cubism runtime
(`mocari` 0.4, MIT) in `rrmj-bevy-infra`, dedicated ~96×112 Live2D character stage beside
each seat + animated speech bubbles (`Pon!`, `Chi!`, `Kan!`, `Riichi!`, `Ron!`, `Tsumo!`)
with procedural Cubism parameter animations (breathing, eye blinking, head nod/bounce,
lip-sync mouth movement) plus custom `.motion3.json`/`.exp3.json` and phrase overrides in
`pack.toml`. Demo Cubism models stay external/gitignored to keep the repository strictly
GPL/MIT-clean; a `uv`-based helper script packages models generated via
`shino369/live2d-from-image` into ready-to-use `rrmj` asset packs.

- [x] 22.1 Plan, crate rules (`mocari` restricted to `rrmj-bevy-infra`), and decisions.
- [x] 22.2 `uv` helper script (`scripts/live2d_pack.py`) to run/package models from
  `shino369/live2d-from-image` (or any `.model3.json` folder) into a valid `rrmj` asset
  pack, plus `.gitignore` for local demo packs under `assets/packs/local-*`.
- [x] 22.3 `rrmj-bevy-infra::live2d`: load standard Cubism `.model3.json` + `.moc3` +
  textures + `.motion3.json` + `.exp3.json` via `mocari`, drive idle breathing/blinking
  and mahjong reaction animations (Pon, Chi, Kan, Riichi, Ron, Tsumo, Draw, Discard), and
  rasterize deformed art meshes (sorted draw order, multiply/additive blends, clipping
  masks) into Bevy `Image` handles; extend `pack.toml` `[characters.<id>]` with per-call
  motions, expressions, and custom phrases.
- [x] 22.4 `rrmj-bevy-ui`: dedicated `CharacterStage` (~96×112 framed portrait window) and
  `SpeechBubble` atoms/molecules synced with Penpot; headless Bevy tests.
- [x] 22.5 `rrmj-bevy`: per-seat Live2D instances on the Table and Main Menu host stage,
  event-driven callout triggers (`Event::Called`, `Event::RiichiDeclared`, `Event::Won`,
  `Event::Kakan`), speech bubble lifetimes, and per-frame Live2D texture updates.
- [x] 22.6 Real Cubism `.moc3` live screenshot verification via `scripts/verify_gui.py`
  (showing rendered Live2D character stages + active callout bubble), stress tests, docs,
  and full quality gates.

### 23. Larger Live2D stages, full-screen arcade callout cut-ins & unique animations

Decided by the user (2026-12-24, in the QA selector, on `feat/bevy`): enlarge per-seat
Live2D character stages (`~144×180` Human/Left/Right, `~116×140` Across at `224×280`
raster) to use the `1280×720` felt cleanly; ship pure-vector brush-calligraphy SVG callout
wordmarks (`assets/media/callouts/*.svg`, keeping git binary-free while allowing pack
display font & callout overrides); play a unique full-screen arcade cut-in overlay for each
of `CHI!`, `PON!`, `KAN!`, `RIICHI!`, `RON!`, `TSUMO!` with a zoomed-in live character
portrait; and replace repetitive looping idle motions with organic gaze/breathing plus
distinct per-reaction Live2D choreography.

- [x] 23.1 Record decisions in `docs/DECISIONS.md` and plan Milestone 23 in `docs/PLAN.md`.
- [x] 23.2 Hand-crafted pure-vector SVG calligraphy callout banners (`chi`, `pon`, `kan`,
  `riichi`, `ron`, `tsumo`) in `assets/media/callouts/`, visually verified and checked by
  `rrmj-assets`.
- [x] 23.3 Upgrade `rrmj-bevy-infra` and `scripts/live2d_pack.py`: higher-res `224×280`
  portraits, organic non-repeating `LookAt` + idle drift, distinct per-reaction Cubism
  choreography, distinct sample motions, callout SVG catalog/loading, and optional pack
  `display_font`.
- [x] 23.4 Add `CalloutCutin` full-screen overlay molecule (`CutinKind` animations &
  palettes) and enlarged stage metrics to `rrmj-bevy-ui` with headless tests.
- [x] 23.5 Wire enlarged seat stages, 60 FPS full-screen cut-in overlays (with deferred
  `HandResult` on `Ron`/`Tsumo` and click/key skip), and pack `display_font` into
  `rrmj-bevy`.
- [x] 23.6 Live headless screenshot verification of enlarged portraits and full-screen
  cut-ins, docs, changelog, stress tests, and full quality gates.

### 19. After the release

- [ ] 19.1 Bevy secondary screens: Replays, Scenarios, Recommendations, Scores overlay,
  Rules cheatsheet, Help, audio (`rodio`/Bevy audio), and animated/Live2D character rigs.
- [ ] 19.2 Online (`rrmj-net`): a wire format of actions and events, a remote agent.
- [ ] 19.3 More rulesets: a new `rules/<name>/` profile with fixtures and a picker.
- [ ] 19.4 A stronger AI (expectimax, a network).

### N. Release

- [ ] N.1 README and examples match the program
- [ ] N.2 Release prep ([agents/RELEASE.md](agents/RELEASE.md)), no tag

## Verification

| Milestone | Checked by hand | Measured (scripts/measure.py) |
| --------- | --------------- | ----------------------------- |
| R | Every screen of the sketches above in a pseudo-terminal (`script -qfec rrmj-ratatui /dev/null`) with `HOME` in a scratch dir: a new match to its first hand result, save and load, a scenario, a replay, settings written back; `rrmj-ratatui < /dev/null` exits 2 | A CPU-only match from deal to end, before and after the restructure: unchanged within noise |
| 17 | AUDIT.md §1 | AUDIT.md §3 |
| 21 | `scripts/verify_gui.py` on an isolated headless Sway/Xwayland session (`rrmj-bevy --no-config --assets assets`): inspected live PNG screenshots of Main Menu, New Game Setup, playable Table, post-discard drawn-tile separation, Pause, and shared save creation | — |
| 22 | `scripts/verify_gui.py --pack <hiyori-pack>` and default SVG mode on isolated headless Sway/Xwayland: inspected live PNG screenshots showing animated Cubism Live2D `Hiyori` on Main Menu host showcase and all 4 Table seats (independent per-seat blinking, clean masks/framing, zero overlap) | — |
| 23 | Live headless Sway/Xwayland screenshots (`scripts/verify_gui.py --pack <hiyori-pack>` + `ron_on_discard.json` Ron scenario): inspected enlarged `152×188` / `144×180` / `116×140` Live2D stages and mid-animation full-screen `RON!` arcade cut-in with zoomed Live2D character, SVG starburst wordmark, and deferred `Hand won` modal | — |

## Progress

- [x] 1–10 Workspace, tiles, wall, turns, calls, win plumbing, match flow, agents and
  replay API, AI easy to hard, the terminal client's first version and its baseline polish.
- [x] 11–12 The full standard ruleset (calls, fu, limits, payments, every yaku), the
  scenario catalogue and RULES.md.
- [x] 13 Terminal functions: navigation, save export, the debug menu, rulesets, the
  recommendations overlay and the full win report.
- [x] 14 Recordings: one format for saves, replays and scenarios (REPLAY.md); replay mode,
  saved games, scenario packs, debug scenarios.
- [x] 15 Hand planning: recommendations as full combinations, rules examples, dora in the
  hand.
- [x] 16 Audit parts 1–3 (AUDIT.md §2).
- [x] 17.1 The rest of the audit: its findings and fixes are AUDIT.md §2–§7, what it left open or
  didn't check is 17.2.
- [x] R.1 Crates in `crates/` (2b93c77).
- [x] R.2 Template rules, docs and tooling.
- [x] R.3 This plan.
- [x] R.4 `rrmj-app`: clock, recordings (the JSON format out of the engine), scenarios.
- [x] R.5 `rrmj-app`: pacing presets, match and resume setups, a seat's decision, the wording.
- [x] R.6 `rrmj-app`: the match in play (`Match`) on an injected clock; `App` holds no `Game`.
- [x] R.7 `rrmj-app`: replay playback (`Playback`) on the clock.
- [x] R.8 `rrmj-ratatui-ui`: the design system (theme and tone tokens, eight atoms, six
  molecules); the frontend draws tiles, badges, the wall meter and dialogs with it.
- [x] R.9 Frontend infrastructure: a strict config, `--no-config`, `Locations` passed down,
  exit code 2 for bad usage and no terminal, a slim `main`, the log in `--log-file` only;
  `tests/cli.rs` runs the binary.
- [x] R.10 `ui/`: the template's loop (`Screen`, `Flow`, `FRAME`) on an injected `Clock` and
  `Events`, `ui/input/` (presses only) with the keybinds; `App` is the root screen and
  takes its time from the loop; the old drawing code waits in `draw/` until R.16.
- [x] R.11 Screens `main_menu`, `recordings` (`Kind`: saves or replays) and `scenarios`
  (`Source`: the player's or debug's), each state + view model + view, on the widgets
  `menu_frame`, `recording_list` and `scenario_list`; a screen's keys return an `Outcome`
  the root acts on, and hand it the entry chosen, so "nothing selected" can't happen.
- [x] R.12 Dialogs `new_game`, `resume` (`Kind`: save, scenario, debug: one picker for the
  three) and `settings` (a copy of the preferences as `Prefs`, applied by the root on each
  change), on the widgets `form_dialog` and `key_hints`; `App` holds one
  `dialog` in place of six fields.
- [x] R.13 Screen `table` (state: what the human is choosing and the cursor; its keys
  return the action to play) on the widgets `playfield`, `seat_panel`, `center_panel`,
  `action_bar` and `tiles`; the replay draws its board with `playfield` too; the old
  `draw/board`, `draw/table`, `draw/widgets` and `draw/render` are gone.
- [x] R.14 Overlays `pause`, `path_prompt` (save the match, import a scenario; the
  `text_input` atom as a `form_dialog` line), `scores`, `recommendations`, `hand_result`
  and `match_over`; `App` holds one `overlay` (the final scores queued behind the last
  hand's result) in place of eleven fields, and the import prompt is a `Dialog` over the
  scenarios screen's `Source`; the old `app/pause`, `app/path_input` and their `draw/`
  modules are gone.
- [x] R.15 Screen `replay` (the playback, the seat shown and the log's scroll; `update`
  brings it to the clock, its keys step and seek), its view model reading the board through
  `playfield`; the old `app/replay_review` and `draw/replay_review` are gone.
- [x] R.16 Overlays `help` (its sections from a `Context`: the screen under it) and `rules`
  (the cheatsheet as its `content/`), held as one `reference` over everything; `App::draw`
  routes the drawing and `draw/` is gone. The help's "Resume setup" section went with it:
  dialogs take keys before the help key, so it was never shown. `App` is the root, in
  `app/` split by what outcomes touch: `menus/`, `play/`, `replay/`, `scenarios/`, `debug/`
  (DECISIONS.md, 2026-12-18); `app/mod.rs` keeps `run` and the routing.
- [x] R.17 `tests/cli.rs` runs the binary with a cleared environment and a temporary HOME:
  no terminal, config and keybinds errors (named file, line and key; a named file that is
  missing; `--no-config`), bad usage and `--help`, `--version`, the log file, and the
  shipped `examples/config.toml` and `examples/keybinds.toml` accepted.
- [x] R.18 Every public item of `rrmj-core` has a doc comment, every module a `//!` summary,
  and the crate's `missing_docs` allowance is gone. Writing them against the code corrected
  `hand_index` in REPLAY.md (the hands dealt before the one in play, 0 in the first) and
  turned up leads for the audit: panics on an empty action list (§5.1), flat modules,
  display wording still in the engine, and public items nothing uses (§10.5).
- [x] R.19 The README lists all four crates; DEBUG_SCENARIOS.md runs `rrmj-ratatui`; every
  crate README, ARCHITECTURE.md §0 and REPLAY.md's API section checked against the tree.
  By hand in tmux (a temporary HOME, 100×30 and 80×24): a new match, a discard, the help,
  the rules, the pause menu, a save, loading it, a debug scenario won by ron, quitting
  (exit 0, the terminal restored). What it found predates the restructure and is in
  AUDIT.md: the own hand cut off on short terminals, a clipped result popup (§7.1), the
  new-game dialog's Enter (§7.6), seat numbering and the "Normal" label (§7.10).
- [x] 21.1–21.8 Bevy GUI vertical slice: Penpot prototype (`rrmj` file: tokens, components,
  menu/dialogs, table/overlays), 38 pure-vector SVG tiles + 4 seat emblems in
  `assets/media/` checked/shipped by `rrmj-assets`, `rrmj-bevy-infra` (resvg SVG rasterizer,
  PNG loader, `pack.toml` asset packs with per-seat portrait slots), `rrmj-bevy-ui`
  (Traditional Riichi Parlour design system), `rrmj-bevy` (Main Menu, New Game, Load Save,
  Settings, playable Table, Pause/Save, Hand Result, Match Over, preview example), CLI
  integration tests, and `scripts/verify_gui.py` screenshot verification.
- [x] 22.1–22.6 Live2D Cubism character support: Penpot Live2D Table board, `uv` pack helper
  (`scripts/live2d_pack.py` for `shino369/live2d-from-image`, `.model3.json` packaging, and
  sample fetch), pure-Rust `mocari` runtime + bounded loader + procedural reactions + CPU
  mask/blend rasterizer in `rrmj-bevy-infra::live2d`, `CharacterStage` & `SpeechBubble` in
  `rrmj-bevy-ui`, per-seat animated Live2D & callout bubbles (`Pon!`, `Chi!`, `Kan!`,
  `Riichi!`, `Ron!`, `Tsumo!`) in `rrmj-bevy`, and live Cubism screenshot verification.
- [x] 23.1–23.6 Enlarged Live2D stages (`152×188` Human, `144×180` Left/Right, `116×140`
  Across at `224×280` raster), 6 pure-vector SVG calligraphy callout banners in
  `assets/media/callouts/`, full-screen unique arcade cut-in overlays (`CalloutCutin`) with
  zoomed Live2D close-up and deferred `HandResult` on `Ron`/`Tsumo`, non-repeating organic
  idle gaze/breathing + distinct per-reaction Cubism choreography, optional pack
  `display_font`, and live `RON!` cut-in screenshot verification.
