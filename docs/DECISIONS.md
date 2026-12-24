# Decisions

Why the project is the way it is. One entry per decision: dependencies above all
(ARCHITECTURE.md §10.2), but also layouts, formats and trade-offs a newcomer would
question. Newest last. When a decision is reversed, add a new entry and point the old one
to it; don't delete history.

Format:

```markdown
## <YYYY-MM-DD> <short title>

**Decision**: <what>. **Why**: <the reason, the constraint>. **Alternatives**: <what else
was considered, and why not>. **Cost**: <weight, binary size, lock-in>, if any.
```

---

## Template defaults

These came with the template; revisit any that doesn't fit the project.

### Workspace: a library and a binary

(Superseded by "Layered crates in `crates/`" below.)

**Decision**: domain logic in `lib<name>`, the program in `<name>`. **Why**: the library
can be tested without a process, reused, and published on its own; the boundary keeps
CLI and config concerns out of the logic (ARCHITECTURE.md §14). **Alternatives**: a single
binary crate; fine for a small tool, but splitting later is harder than starting split.

### Quality gates in one script

**Decision**: `scripts/gates.sh` runs locally the commands the lint, typos, deny, test and
doc workflows run in CI. **Why**: one command before committing instead of nine, with a
PASS/FAIL summary. When a workflow's command changes, change the script too.
**Alternatives**: `just` or `cargo xtask` (one more tool, or a crate to build first).

### Python for measurements

**Decision**: `scripts/measure.py` (Python 3 standard library). **Why**: peak memory needs
`wait4`, which a shell can't reach portably and `/usr/bin/time` isn't always installed.
**Alternatives**: `hyperfine` (no memory numbers; not always installed).

### Layered crates in `crates/`

**Decision**: every crate lives in `crates/`, in layers with dependencies pointing down
only: `<name>-core` (domain, no IO), `<name>-app` (use cases and ports), the frontends
(`<name>`, the command line; `<name>-tui`), and a design system per UI toolkit
(`<name>-tui-ui`). `scripts/init.sh --ui none` drops the UI crates. **Why**: a frontend
that holds loading, saving or a session's logic has to be copied for the next frontend or
tool; a design system that can see the domain grows domain logic. Separate crates make the
compiler enforce both. **Alternatives**: a library and a binary (the earlier default: no
place for use cases shared by two frontends, and UI code mixed into the binary), one
library with features (a frontend's code still reaches everything). **Cost**: more
manifests; a tiny tool may merge the core and the use cases until it needs them apart.

### The crate rules are one table, checked by a gate

**Decision**: `crates/README.md` holds the graph, a table of what each crate may depend on
(workspace crates, those its tests add, and the restricted libraries: those that decide a
terminal, a toolkit, a command line or a file format) and who owns what.
`scripts/check_crates.py` (the `crates` gate, and a CI job) fails on any manifest that
breaks it and on a diagram that disagrees with the table. **Why**: prose rules drift;
a table that a gate reads can't. **Alternatives**: rules only in prose (checked by people
and audits), a Rust test (needs a host crate outside the graph). **Cost**: a table edit
for each new crate, edge or restricted library; Python 3 for the gates.

### UI: design system, screens as state + view model + view

**Decision**: a UI is a design system crate (`tokens/`, `atoms/`, `molecules/`, each built
from the levels below it; plain values only, no domain) and a frontend crate whose screens
are three parts: `mod.rs` (state and what keys do), `view_model/` (a pure function from the
state to a plain struct) and `view/` (a pure function from that struct to the frame), with
domain-aware widgets as `Props`, a pure `props(...)` and `render`. The loop takes its clock
and key source as ports. **Why**: what a screen says is tested without a terminal, how
it's laid out from a view model built by hand, and the loop without waiting; the look is
set in one place; a second frontend reuses the same reading of the use cases.
**Alternatives**: draw functions that read state directly (every test goes through the
terminal), one `ui/` module with a file per element (look and domain mixed), a fourth
"organisms" level (anything that big knows the domain, so it's a frontend widget).

### A GUI's display protocol in a platform crate

**Decision**: a GUI drawn on a display protocol (Wayland, X11) keeps the protocol in a
library crate of its own (`<name>-wayland`): the connection, surfaces, buffers, outputs and
input as plain events. The headless library never sees it, and neither does the frontend's
screen code, which reaches it through ports; the design system draws on a canvas it is
given. **Why**: the protocol plumbing and the look change for different reasons and are
tested differently (a compositor versus an in-memory canvas); in the headless library it
would make the domain need a display, and in the frontend it would mix with screens.
**Alternatives**: the protocol in the headless library (not headless any more), or in the
frontend binary (protocol, look and screens in one crate, testable only with a
compositor).

### Fakes at ports, no mock library

**Decision**: what tests can't use for real (time, input, a terminal, a network) sits
behind a port, and tests give it a hand-written fake (`ManualClock`, scripted keys,
`TestBackend`). **Why**: expectations on calls pin how code works inside, so refactors
break mock-based tests while behaviour is unchanged; fakes are asserted on results and
state. **Alternatives**: `mockall` (the above).

### Questions go through the QA selector, up front

**Decision**: agents ask every open question before a job starts, in the question
selector: one decision per question, options with the recommended one first, each
explaining its pros and cons, a preview where designs are compared (AGENTS.md rule 9).
A point enters the docs only once agreed there (rule 12). **Why**: the user decides
everything that matters once, with the trade-offs in front of them, instead of finding a
guess built into the code. **Alternatives**: questions in prose (easy to miss, no
trade-offs), deciding and reporting afterwards (rework when the guess was wrong).

### `ratatui` for terminal UIs

**Decision**: `ratatui` (with its `crossterm` backend, re-exported as
`ratatui::crossterm`), only in the TUI design system and frontend. **Why**: the maintained
standard for Rust TUIs, with a `TestBackend` for layout tests. **Alternatives**: `cursive`
(retained-mode, harder to test as pure functions), raw `crossterm` (every widget by hand).
**Cost**: about 40 crates in the build of the TUI crates; none in the headless ones.

### `thiserror` and `tempfile`

**Decision**: `thiserror` for error enums (ARCHITECTURE.md §6); `tempfile` for tests'
directories (§7.3). **Why**: the standard ways to write both, small and maintained.
**Alternatives**: hand-written `Display` and `Error` impls (boilerplate), fixed paths
under `/tmp` (shared between tests, not cleaned).

### Dependabot: one grouped pull request

**Decision**: dependabot groups every Cargo update, majors included, into one weekly pull
request, and every GitHub Actions update into another. **Why**: one pull request a week to
review and merge, and the lockfile moves as a whole instead of in conflicting single-crate
pull requests. **Alternatives**: majors in pull requests of their own (a breaking major
never holds back the rest, at the cost of more pull requests). **Cost**: a major that
breaks the build holds the whole group until it's fixed in that pull request.

### Issue forms and pull request template

**Decision**: YAML issue forms in `.github/ISSUE_TEMPLATE/` (bug report and feature
request, with GitHub's default `bug` and `enhancement` labels and `blank_issues_enabled: true`
in `config.yml`), plus a concise `.github/PULL_REQUEST_TEMPLATE.md` covering summary,
verification and a short checklist tied to `scripts/gates.sh`, tests, and docs/CHANGELOG.
**Why**: structured forms prompt for reproduction steps, version, and context without
reporters breaking Markdown headings, while keeping blank issues open avoids friction for
chores or questions; the PR template reinforces the repository's own gates without
boilerplate. **Alternatives**: Markdown issue templates (no required fields or structure),
disabling blank issues (friction when GitHub Discussions isn't enabled), a checklist-free
or heavyweight PR template. **Cost**: YAML forms only render as interactive forms on
GitHub's web UI (CLI falls back to plain text), and default labels are ignored if deleted.

---

## This repository

### 2026-12-17 Crates named `rrmj-<layer>`, frontends after their toolkit

**Decision**: the template's layers, named without a `lib` prefix as in the way- projects:
`rrmj-core` (the rules engine, formerly `librrmj`), `rrmj-app` (use cases), and per UI
toolkit a design system and a frontend named after it: `rrmj-ratatui-ui` and
`rrmj-ratatui` (formerly the binary `rrmj`); later `rrmj-bevy-ui` and `rrmj-bevy`. Agreed
with the user. **Why**: a GUI frontend is planned, and it must reuse the session, saving
and loading code instead of copying it out of the terminal client; one naming scheme for
every crate. **Alternatives**: keep `librrmj` (the template allows it; one name would break
the scheme), name the terminal frontend `rrmj-tui` (the toolkit name tells the two
frontends apart better). **Cost**: the crates.io name `librrmj` is left behind; users of
the library switch to `rrmj-core`.

### 2026-12-17 Every frontend shares the config and data directories

**Decision**: every frontend reads `~/.config/rrmj/` and keeps its recordings and scenarios
in `~/.local/share/rrmj/` (or the XDG directories). Agreed with the user. **Why**: a match
saved in the terminal opens in the GUI, and existing users keep their files.
**Alternatives**: a directory per frontend (independent, but saves don't travel and
existing files are lost). **Cost**: the frontends agree on `config.toml`'s shared keys; a
toolkit's own settings (keybinds, theme) get their own file or section.

### 2026-12-17 The recordings' JSON format belongs to `rrmj-app`

**Decision**: `rrmj-core` owns the recording's data model (snapshots, validation, restore,
playback) with `serde` derives behind its `serde` feature; reading and writing the JSON
text, its migrations, and the files are `rrmj-app`'s. **Why**: the domain holds no file
formats (ARCHITECTURE.md §1.1); a frontend never needs the format, only the use cases that
load and save. **Alternatives**: the format in the engine (where it was: the engine then
depends on `serde_json` and does IO on readers and writers). **Cost**: the engine's own
fixture tests parse the JSON with `serde_json` as a dev-dependency.

### 2026-12-17 Wording every frontend shows lives in `rrmj-app`

**Decision**: the text that reports what happened in a match (an event's description, a
hand's outcome, seat, difficulty and timer labels) is built in `rrmj-app`'s `text` module;
the wording of a screen (titles, hints, what a key does) is its view model's. **Why**: the
terminal and the GUI must say the same thing about the same match; a second frontend
reuses, never copies (ARCHITECTURE.md §1.1). **Alternatives**: all wording in each
frontend's view models (copied per frontend), or in the engine (the engine already labels
yaku and scores, but reports are a use of the engine, not a rule).

### 2026-12-17 Only the engine is published

**Decision**: `rrmj-core` is published to crates.io; `rrmj-app`, the design systems and the
frontends have `publish = false`, and releases ship the frontends as binaries. **Why**: as
before the restructure: the engine is the reusable library; the use cases and the look are
this game's. **Alternatives**: publish every crate (each needs its dependencies published
first, for no user yet).

### 2026-12-17 A fourth gate level: the engine alone, minimal

**Decision**: the gates and CI also run clippy and the tests with
`-p rrmj-core --no-default-features` (`core-minimal`). **Why**: Cargo unifies a crate's
features across the workspace, and the frontends turn on the engine's `ai` and `serde`, so
`--workspace --no-default-features` never compiles the minimal engine; an audit found dead
code only that level shows (AUDIT.md §1). **Alternatives**: none that check it.

### 2026-12-17 `missing_docs` waits for the engine's API to settle

**Decision**: the workspace warns on `missing_docs` (ARCHITECTURE.md §12), and `rrmj-core`
allows it, with the reason in the attribute, until the documentation step of the
restructure (PLAN.md). **Why**: 618 public items predate the rule, and the restructure
moves or removes some of them; documenting them first would be done twice.
**Alternatives**: document everything before the restructure (wasted on items that move).

### 2026-12-17 The audit in progress keeps its plan

**Decision**: the audit begun before the restructure (`docs/AUDIT.md`, parts 1 to 3 done)
continues with its own parts after the restructure, with paths updated; its final report
takes the template's form (docs/templates/AUDIT.md). Agreed with the user. **Why**: its
rules and AI parts have no place in the template's generic areas, and the findings so far
stay valid. **Alternatives**: restart it under docs/agents/AUDIT.md (a new baseline, the
mahjong parts added back as areas).

### 2026-12-17 The config is strict, and named files must exist

**Decision**: `config.toml` is read through `serde` with `deny_unknown_fields`; values are
checked as they are read (a seat 0–3, a known difficulty and rules profile), and errors
name the file, line and key on one line. A file named with `--config` or `--keybinds` must
exist; the default ones are read if present; `--no-config` reads none and makes the
Settings screen save nothing. An unknown `theme` still falls back to the default (custom
theme files are planned), and a timer that isn't a preset still becomes the default (an
audit lead, AUDIT.md §7.8). The default locations (`Locations`) are found once in `main`
and passed down. **Why**: ARCHITECTURE.md §3.3; a misspelt key silently ignored is a
setting that never applies; passing the locations keeps tests off the real `HOME`.
**Alternatives**: warn about unknown keys and go on (a warning on a terminal the game is
about to take over is never read).

### 2026-12-17 The terminal frontend logs to a file, or not at all

**Decision**: `rrmj-ratatui` appends its log to the file `--log-file` or `log_file` names
and logs nothing without one; `log_level` is one of the five `tracing` levels, and
`RUST_LOG` is not read. A log file that can't be opened is bad usage (exit 2).
`tracing-subscriber` is built with only `fmt` and `std`, no `env-filter` or `ansi`.
**Why**: ARCHITECTURE.md §5 (a UI logs to a file only: the log was drawn over the game,
AUDIT.md §1) and §3.3 (behaviour is set by flags and the config, not the environment);
fewer dependencies. **Alternatives**: a default log file under `$XDG_STATE_HOME/rrmj/` (a
file that grows unasked, for a log few players read); keeping `RUST_LOG` (a second way to
configure, outside the rules).

### 2026-12-18 The terminal frontend's root is `app/`, split by concern

**Decision**: `rrmj-ratatui`'s `App` is the root: it holds the base screen (a menu, the
table or a replay), the dialog or overlay over it, the help or cheatsheet over everything,
the match and the replay; it hands each key to the one on top and acts on the `Outcome` it
returns, through the use cases (`rrmj-app`) and the config. It lives in `app/`
(ARCHITECTURE.md §4.2: the application runs the use cases), split into folders by what the
outcomes touch: `menus/`, `play/` (the match), `replay/`, `scenarios/`, `debug/`;
`app/mod.rs` keeps `run`, the routing of keys and of drawing, and the loop's `Screen`.
**Why**: the screens stay pure (state, view model, view; no IO), and every IO a key leads
to is in one module; a GUI frontend writes its own root, its own screens, over the same
use cases. **Alternatives**: a `screens/root/` (a screen that does IO, against §4.1); one
`app/mod.rs` of a thousand lines (the old state machine's shape).

### `rand` for the wall and the AI

**Decision**: `rand` shuffles the wall and drives the AI's choices, from a seed the match
records. **Why**: a recorded seed replays the same match; the standard RNG crate.
**Alternatives**: `fastrand` (no seedable `StdRng` with the same stability), a hand-written
generator.

### `serde` and `serde_json` for recordings

**Decision**: recordings (saves, replays, scenarios) are JSON through `serde`
(docs/REPLAY.md). **Why**: readable and hand-editable for scenario authors; the standard
pair. **Alternatives**: TOML (poor for long event logs), a binary format (not editable).

### `clap`, `toml`, `tracing` and `tracing-subscriber` in the frontends

**Decision**: `clap` (derive) parses the command line, `toml` reads the config and
keybinds, `tracing` with `tracing-subscriber` logs (ARCHITECTURE.md §3, §5). **Why**: the
template's defaults for a frontend. **Alternatives**: hand-written argument parsing, `log`.

## 2026-12-21 Quick gate per commit, all gates before a push

**Decision**: every commit passes `scripts/gates.sh quick` (formatting, clippy and tests at
the default level); the full `scripts/gates.sh` runs once, before a push and before an
agent reports a job done (AGENTS.md rule 1, ARCHITECTURE.md §11). **Why**: the full run
builds clippy and the tests three times, too slow for small commits; the quick gate still
keeps each commit building and passing its tests, so commits can be cherry-picked and
bisected. **Alternatives**: the full gates on every commit (slow, and it pushes towards
bigger commits); only `cargo check` and fmt per commit (a commit with a failing test can
land). **Cost**: a failure at another feature level, in the docs or in `cargo deny` shows
up at the end of a job instead of at the commit that caused it.

## 2026-12-21 `cargo update` at the start of every job

**Decision**: every job starts with `cargo update`; a changed `Cargo.lock` passes the quick
gate and is committed on its own, `chore: bump deps`, before any other change (AGENTS.md
rule 7, WORKFLOW.md phase 0). **Why**: the work is built and tested against current
dependencies, and the bump can be cherry-picked or reverted apart from the work.
**Alternatives**: updating once before a push (the work was tested against stale
dependencies; a break shows up late); folding the lock into the first change (unrelated
churn in that commit). **Cost**: one more commit in most jobs.

## 2026-12-21 Manual upgrades weighed, never silent

**Decision**: after `cargo update`, agents check what it could not apply (new majors) and
new APIs of updated crates; each that would improve the project goes to the user in the QA
selector with its pros, cons and price, and is done only if picked (AGENTS.md rule 7,
WORKFLOW.md phase 0). **Why**: a major upgrade can remove code or speed things up, but it
can also break an interface or raise the MSRV; the user decides with the trade-off in
front of them. **Alternatives**: waiting for dependabot's weekly pull request (no
assessment of what the upgrade buys); upgrading majors without asking (surprise breakage).
**Cost**: one more question in jobs where an upgrade is worth it.

## 2026-12-21 Smallest commits, one changelog commit per job

**Decision**: each commit is the smallest change that stands on its own (builds, passes the
quick gate, carries its tests and the docs it makes true); CHANGELOG lines are written
together in one `docs: update changelog` commit before a push (AGENTS.md rule 2,
WORKFLOW.md § Commits). **Why**: small commits can be cherry-picked onto other branches and
reverted alone; a CHANGELOG line in each commit makes nearly every cherry-pick conflict on
`CHANGELOG.md`. **Alternatives**: the changelog line in each commit (complete commits, but
conflicting cherry-picks); tests, code and docs in separate commits (a fix could be picked
without its regression test, and a test-only commit fails on its own). **Cost**: a
cherry-picked change needs its changelog line picked or written by hand.

## 2026-12-21 The user picks the branch

**Decision**: agents always ask, in the QA selector, which branch a change goes into (a new
branch, the current one, or another), even when nothing else is open (AGENTS.md rule 9).
**Why**: where a change lands (a pull request, a release branch, straight onto the default
branch) is the user's decision, and a wrong guess means moving commits around.
**Alternatives**: always a new `feat/`/`fix/` branch (wrong when the user works on one
branch, or wants the change on an existing one). **Cost**: one question in every job.

## 2026-12-21 Skills in `.agents/skills`, linked for Claude Code

**Decision**: the skills live in `.agents/skills/`, which Codex and Antigravity read; the
symbolic link `.claude/skills` points there for Claude Code, which reads only
`.claude/skills/`. **Why**: one copy of each skill for every agent; the vendor-neutral path
is read by two of the three without help. **Alternatives**: a copy per agent (they drift
apart); `.claude/skills` as the real directory and `.agents/skills` as the link (the same,
with the link on the side of the agents that read the shared path). **Cost**: a Windows
clone without symbolic links enabled (`core.symlinks`) gets a text file instead of the
link, and Claude Code finds no skills there.

## 2026-12-21 One `AGENTS.md` for every coding agent

**Decision**: `AGENTS.md` holds the instructions for every agent, with a table of what
each one reads, where its skills are and which tool is its QA selector (Claude Code
`AskUserQuestion`, Codex `request_user_input`, Antigravity `ask_question`), and how to
ask without one. `CLAUDE.md` only imports it (`@AGENTS.md`), because Claude Code reads
`AGENTS.md` itself only when there is no `CLAUDE.md`. **Why**: Codex, Antigravity and most
other agents read `AGENTS.md`; one file means no two agents follow different rules
(AGENTS.md rule 12). Procedures stay in `docs/agents/` and the skills, so `AGENTS.md`
stays short, well under Codex's 32 KiB and Antigravity's 24 KB per-file limits.
**Alternatives**: a file per agent (`CLAUDE.md`, `GEMINI.md`, ...) with copied rules
(they drift apart); a symbolic link `CLAUDE.md` → `AGENTS.md` (no place for lines only
Claude Code needs, and Claude Code's editing tools refuse to write through it).

## 2026-12-21 crates.io publishing off for now

**Decision**: the crates.io job of the deploy workflow is commented out; a tag makes the
GitHub release only. **Why**: the user stopped crates.io publishing in every project for
now, until they decide how it goes on. **Alternatives**: keep publishing here.

## 2026-12-22 Requirements name the major only

**Decision** (the user): dependency requirements in the `Cargo.toml` files name the major
only: `"1.2.3"` and `"1.2"` become `"1"`; before 1.0 the minor (`"0.32"`); `0.0.z`
requirements and those with an operator (`=`, `~`, ranges) are unchanged. **Why**: the
user's choice: an update within a major changes only `Cargo.lock`, which keeps the exact
versions; the manifests change for a new major. **Alternatives**: full `x.y.z`
requirements (every update edits the manifests). **Cost**: the manifests no longer state
the lowest version the code works with; a minimal-versions resolution could pick a release
without an API the code uses.

## 2026-12-23 Every key is bindable

**Decision** (the user, in the audit's questions): the keys that were fixed in the code
(the replay's, scrolling, the rules' `y`, the scenario lists' `f` and `i`) are actions in
`keybinds.toml` like the rest, with the same keys as defaults, and the help and the hints
name the bound keys. **Why**: a rebound key worked on some screens and not on others.
**Alternatives**: document the fixed keys (still surprising). Text typed into a prompt and
Ctrl-C stay fixed: the first must take every letter, the second must always stop the
program.

## 2026-12-23 Seats are named by the wind of the hand being played

**Decision** (the user, in the audit's questions): in a match a seat is named by its wind in
that hand and its place, `South (You)`, `West (Right)`, everywhere: the table, the results,
the log, the standings, the lists of saves; a ron is "from West". Seat numbers are never
shown. Only the forms before a match name a seat by the wind it starts as. The names live
in `rrmj_app::text::SeatNames`; the engine keeps seat indexes and no longer words them.
**Why**: the names were the starting winds all match long, so from the second hand on the
dealer was not "East" on the table while the seat wind yaku said it was. **Alternatives**:
keep the starting winds (wrong riichi usage); places only (no way to read the seat wind).

## 2026-12-23 The new-game form opens on "Start match"

**Decision** (the user, in the audit's questions): the form opens with its cursor on
"Start match", `>` marks only the line under the cursor, Enter on a field still changes it,
and who sits where is shown, not edited: the human moves with "Your seat". **Why**: the
"Human/CPU" switch undid itself on every press, and the `>` before "Start match" said Enter
would start while the cursor was on a seat. **Alternatives**: make the switch work, with an
all-CPU match to watch (a feature of its own, not wanted now).

## 2026-12-23 A timer in the config is one of the presets, or an error

**Decision**: a `cpu_step_delay_ms`, `turn_timer_ms` or `response_timer_ms` that isn't a
preset stops the start with a message that lists the presets, as every other wrong value
does. **Why**: it was replaced by the default without a word, so `turn_timer_ms = 14000`
played with 30 seconds. A recording's own timers still fall back: they aren't the
player's to fix. **Alternatives**: any value (the Settings screen cycles through presets,
and a huge one overflows a deadline).

## 2026-12-23 Texts are Fluent messages, asked for by `t!`

**Decision** (the user): every text of the game is a Fluent message in
`assets/locales/<language>/*.ftl`, English only for now, asked for by a literal key:
`t!("pause-resume")`, `t!("replay-hands", count = 3)`. `rrmj-i18n` holds the texts and does
no IO; one language is installed at the start for the whole program, with English behind it.
`--help`, the errors before the screen and the log stay English: they come before the
language is known, and are searched for and reported. Tile names (`5pr`), key names (`Esc`)
and file keys are notation, not text. **Why**: as in the user's other projects, with plural
forms a format string can't express; literal keys let a test check every use against the
files. **Alternatives**: a locale object passed to every screen (a parameter on nearly every
function); generated functions (a generator to maintain).

**`fluent-bundle` 0.16** (last release 2025-05) is an exception to the one-year rule the user
accepted: it is the official implementation, active, without an advisory, for a syntax that
doesn't change. **Alternatives**: `fluent-templates` (current, but the same `fluent-bundle`
underneath with a second loader). **Revisit**: if it is archived or gets an advisory.

## 2026-12-23 Assets stay outside the program

**Decision** (the user): the game reads its assets when it starts, from `--assets DIR` or
else `assets/` beside the program, and nothing is compiled in. One crate, `rrmj-assets`,
finds, reads and checks them; its tool (`check`, `build`) is behind the feature `tool`, so
the game doesn't take `clap` through it. **Why**: a text or a translation can be changed
without building anything, and the GUI's art will be too large to compile in. **Cost**:
`cargo install` alone gives a program without its assets, and a release or a package ships
both. **Alternatives**: built in, with a folder that overrides single files (two sources to
load); built in only; a loader and a builder in two crates.

## 2026-12-23 The cheatsheet is a TOML file, laid out by the frontend

**Decision**: `assets/cheatsheet/<language>.toml` holds what the cheatsheet says (sections,
yaku, tables), `rrmj-assets` reads it into plain values, and the frontend makes lines of
them. **Why**: it is a document of 170 lines with a structure, not messages the code asks
for by name, and another frontend will lay it out its own way. The config is TOML already, so
it costs `rrmj-assets` a dependency and the game none. **Alternatives**: Fluent messages (a
key per line, and the structure left in code); Markdown (a parser more, and no colours for
its sections).

## 2026-12-23 Easy builds its hand, three discards in ten careless

**Decision** (the user, from the audit): the easy CPU discards by shanten like Medium, but
three discards in ten are any tile; it sees two in ten of the calls that would help and never
folds against a riichi. **Why**: it played at random and won 0.1 % of hands, which is no
opponent. **Measured** over 240 matches each, against three Mediums: 7.0 % of hands and 14
first places at three in ten; 15.2 % at one, 10.2 % at two, 3.8 % at four. One Medium against
three such Easies still comes first in 182 of 240. **Alternatives**: more careless (idle
again), less (close to Medium).

## 2026-12-23 Three-crate Bevy layout (`rrmj-bevy-ui`, `rrmj-bevy-infra`, `rrmj-bevy`)

**Decision** (the user, in the QA selector): the Bevy GUI is three workspace crates:
`rrmj-bevy-ui` (the pure Bevy design system: tokens, atoms, molecules; zero domain logic),
`rrmj-bevy-infra` (Bevy media IO, SVG rasterization, and user asset-pack overlay resolution),
and `rrmj-bevy` (the binary frontend: CLI, shared config, screens as state + view model +
view, domain widgets, wired to `rrmj-app` unchanged). **Why**: keeps pure widgets decoupled
from media/pack loading and keeps all headless crates (`rrmj-core`, `rrmj-app`, `rrmj-i18n`,
`rrmj-assets`, `rrmj-ratatui-ui`, `rrmj-ratatui`) completely free of Bevy. **Alternatives**:
two crates (`rrmj-bevy-ui` + `rrmj-bevy`), which mixes media IO and pack resolution into
either the binary or the design system. **Cost**: one extra crate manifest in the workspace.

## 2026-12-23 `bevy` 0.20 with `default-features = false`

**Decision**: `bevy = "0.20"` in `[workspace.dependencies]` with `default-features = false`
and `features = ["std"]`; each Bevy crate enables only the features it uses (`bevy_ui_widgets`,
`ui_picking` in `rrmj-bevy-ui`; `bevy_image`, `bevy_asset`, `bevy_text`, `png` in
`rrmj-bevy-infra`; `async_executor`, `keyboard`, `mouse`, `bevy_winit`, `bevy_state`, `x11`,
`wayland`, `bevy_ui_render`, `png`, `default_font` in `rrmj-bevy`). **Why**: latest stable
major release, avoids pulling 3D PBR/audio/networking crates we do not need, and lets unit
tests run headlessly with `MinimalPlugins`. **Alternatives**: `bevy` default features (much
heavier compile time and binary size); `iced` or `egui` (less suited to animated tabletop
layout and future character/Live2D rendering). **Cost**: substantial initial build time for
the Bevy crates; zero impact on headless crates.

## 2026-12-23 SVG-first tiles and vector emblems rasterized via `resvg` 0.51

**Decision** (the user, in the QA selector): the shipped mahjong tiles (all 34 faces, 3 red
fives, and the tile back) and default seat wind emblems are vector `.svg` files under
`assets/media/` built from pure geometric SVG paths (no external font dependency).
`rrmj-bevy-infra` rasterizes `.svg` assets to RGBA8 Bevy `Image` handles at load time using
`resvg = "0.51"` (Apache-2.0 OR MIT, latest stable release Dec 2026), while also supporting
`.png` images for user-provided artwork. **Why**: SVGs stay small, crisp at any HiDPI scale,
git-friendly, and trivial for modders to edit, while `resvg` decouples SVG support from
Bevy-version-specific third-party plugins. **Alternatives**: pre-rendered PNG files only (larger
binary assets in git, fixed resolution); third-party `bevy_svg` plugins (often lag behind
new Bevy majors). **Cost**: `resvg` and `tiny-skia` in `rrmj-bevy-infra` only (restricted
in `crates/README.md`).

## 2026-12-23 External asset packs and per-seat character portrait slots

**Decision** (the user, in the QA selector): every seat nameplate includes a dedicated
portrait/avatar slot (defaulting to the East/South/West/North crest SVG), and
`rrmj-bevy-infra` supports external asset packs (`--pack NAME|PATH` or `pack` in `bevy.toml`,
discovered under `assets/packs/` and `~/.local/share/rrmj/packs/`). A pack's `pack.toml`
declares metadata and optional overrides for tiles, table backgrounds, fonts, and per-seat
portraits (`seat_0`..`seat_3` or `human`/`cpu_1`..`cpu_3`, PNG or SVG), with a reserved
`[characters]` section designed to accommodate future animated sprite sheets or Live2D rigs
without breaking the core or UI architecture. **Why**: lets players drop in custom themes
and character art (such as anime portraits) without touching Rust code, matching the
external-assets principle. **Alternatives**: hard-coded built-in assets (not moddable).

## 2026-12-23 Traditional Riichi Parlour design system synced with Penpot

**Decision** (the user, in the QA selector): the GUI visual language is Traditional Riichi
Parlour (deep baize felt `#0D3B2E`, walnut/lacquer panels `#1B1410`, brass trim `#5C4735`,
ivory tiles `#F6F1E3`, antique gold `#E5B85C`, vermilion `#D94436`, jade `#4EA885`),
prototyped in Penpot (`rrmj` file) and mirrored 1:1 in `rrmj-bevy-ui::tokens`. **Why**:
gives authentic riichi table contrast and a single visual spec for atoms, molecules, and
screens. **Alternatives**: dark minimal slate or bright washi themes (can be added later as
additional palettes or asset packs).

## 2026-12-23 Allow `MIT-0` in `deny.toml`

**Decision**: allow the OSI-approved `MIT-0` (MIT No Attribution) license in `deny.toml`.
**Why**: Bevy 0.20's shader/GPU buffer layout dependency `encase` is licensed under `MIT-0`,
which is strictly more permissive than `MIT` and compatible with `GPL-3.0-only`.
**Alternatives**: none without dropping `bevy`.

## 2026-12-23 Pure-Rust Live2D Cubism support via `mocari` 0.4

**Decision** (the user, in the QA selector): load and animate standard Live2D Cubism
3/4/5 models (`.model3.json`, `.moc3`, `.motion3.json`, `.exp3.json`, PNG textures) in
`rrmj-bevy-infra` using `mocari = "0.4"` (MIT license, released Nov 2026, pure Rust),
rendering each active character into a per-seat Bevy `Image` portrait with clipping masks
and blend modes, driven by procedural Cubism parameter animations (breathing, blinking,
head nod/bounce, lip-sync) plus optional custom `.motion3.json`/`.exp3.json` files and
localized/custom call phrases in `pack.toml`. **Why**: 100% open-source GPL-3.0-compatible,
zero proprietary Cubism Core binaries to distribute, no `unsafe` FFI (keeps
`unsafe_code = "forbid"`), and loads models exported by `shino369/live2d-from-image`,
VTube Studio, and Live2D Cubism Editor directly. **Alternatives**: official
`live2d-cubism-core-sys` C FFI (proprietary SDK cannot be bundled in GPL-3.0, requires
manual EULA download per user and `unsafe` FFI). **Cost**: `mocari` is an independent
0.4.x runtime; restricted strictly to `rrmj-bevy-infra` in `crates/README.md`.

## 2026-12-23 External/gitignored Live2D demo models and `uv` pack helper

**Decision** (the user, in the QA selector): third-party Live2D demo characters (whose
artwork is not licensed under GPL-3.0/MIT) are never committed to the repository; local
demo packs under `assets/packs/local-*` are gitignored (and skipped by `rrmj-assets check`
when ignored or placed in `~/.local/share/rrmj/packs/`), and `scripts/live2d_pack.py`
provides a `uv`-compatible helper to package models produced by
`shino369/live2d-from-image` (or any `.model3.json` directory) into a ready-to-use `rrmj`
asset pack. **Why**: keeps repository licensing clean while letting players drop any
Live2D model into `~/.local/share/rrmj/packs/` or pass `--pack PATH`.

## 2026-12-24 Larger Live2D stages, full-screen arcade cut-ins, and pure-vector SVG callout banners

**Decision** (the user, in the QA selector, staying on `feat/bevy`):
1. Enlarge per-seat Live2D character stages to `~144×180` (Human & Left/Right) and
   `~116×140` (Across) at `224×280` internal raster resolution, placing the human character
   stage on the bottom-left alongside the river, action bar, and 14-tile hand so the
   `1280×720` tabletop makes full use of screen space.
2. Ship pure-vector brush-calligraphy SVG callout banners under `assets/media/callouts/`
   (`chi.svg`, `pon.svg`, `kan.svg`, `riichi.svg`, `ron.svg`, `tsumo.svg`) with zero binary
   font files in git (binary packs/fonts stay external or in GitHub Release archives, with
   optional `table.display_font` and `callouts/<key>.{png,svg}` overrides in `pack.toml`).
3. Play a unique full-screen arcade/anime cut-in overlay (`GlobalZIndex(20)`, non-blocking,
   skippable, calm fade under `reduced_motion`) with a zoomed-in live character portrait
   and distinct animation choreography/motifs for each call (`CHI!`, `PON!`, `KAN!`,
   `RIICHI!`, `RON!`, `TSUMO!`), delaying the `HandResult` modal on `RON`/`TSUMO` until the
   cut-in finishes or is skipped.
4. Replace repetitive single-motion Live2D looping with organic multi-frequency idle drift,
   `LookAt` gaze shifts, varied per-seat blink intervals, distinct per-reaction procedural
   choreography, and distinct sample motions in `scripts/live2d_pack.py`.
**Why**: fills unused felt cleanly, gives every mahjong call unmistakable visual impact,
keeps git 100% text-only for assets, and makes Live2D characters feel genuinely alive.
