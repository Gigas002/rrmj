# The crates

Every crate of the workspace, what it may depend on and what it owns. **This structure is a
rule**: a change to it needs a reason, the user's agreement, and lands here first.
`scripts/check_crates.py` (the `crates` gate) checks every manifest against the table and
the diagram below, so neither can drift from the code. The layers and why they exist are in
[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) §1 and §14.

## Names

A crate is named `rrmj-<layer>`, and a design system or a frontend after its UI toolkit. No
`lib` prefix. Each crate sits in `crates/<name>/`.

| Name | Layer |
| ---- | ----- |
| `rrmj-core` | Domain: the rules engine, its types and state; no IO |
| `rrmj-app` | Use cases: what every frontend does with the engine, and the ports |
| `rrmj-i18n` | The texts a player reads: Fluent, no IO |
| `rrmj-assets` | The assets folder: found, read, checked; and the tool that ships it |
| `rrmj-<toolkit>-ui` | Design system: one UI toolkit's look and reusable widgets, from plain values |
| `rrmj-<toolkit>` | Frontend: a binary on that toolkit |

The terminal frontend is `rrmj-ratatui`, on the design system `rrmj-ratatui-ui`. A GUI comes
after the audit and once the game is feature-complete: `rrmj-bevy` on `rrmj-bevy-ui`, using
`rrmj-app` unchanged. They join the table below when that work starts.

## The graph

Arrows point from a crate to what it may depend on. Dependencies point down only.

```mermaid
flowchart TD
    subgraph frontends [Frontends: binaries]
        ratatui_frontend[rrmj-ratatui: the terminal UI]
    end
    subgraph ds [Design systems: no domain logic]
        ratatui_ui[rrmj-ratatui-ui]
    end
    app[rrmj-app: use cases, ports]
    core[rrmj-core: domain, no IO]
    i18n[rrmj-i18n: texts, no IO]
    assets[rrmj-assets: the assets folder, and its tool]

    ratatui_frontend --> app
    ratatui_frontend --> assets
    ratatui_frontend --> core
    ratatui_frontend --> i18n
    ratatui_frontend --> ratatui_ui
    app --> core
    app --> i18n
    assets --> i18n
```

## The rules

<!-- crates:begin -->
| Crate | Depends on | Tests also use | Restricted dependencies |
| ----- | ---------- | -------------- | ----------------------- |
| `rrmj-core` | | `serde_json` | |
| `rrmj-i18n` | | | `fluent-bundle` |
| `rrmj-assets` | `rrmj-i18n` | | `clap`, `toml` |
| `rrmj-app` | `rrmj-core`, `rrmj-i18n` | | `serde_json` |
| `rrmj-ratatui-ui` | | | `ratatui` |
| `rrmj-ratatui` | `rrmj-app`, `rrmj-assets`, `rrmj-core`, `rrmj-i18n`, `rrmj-ratatui-ui` | | `clap`, `ratatui`, `toml`, `tracing-subscriber` |
<!-- crates:end -->

- **Depends on**: the workspace crates a crate may use; **Tests also use**: the workspace
  crates and restricted libraries its tests may add (`[dev-dependencies]`: the engine's
  tests read the JSON fixtures of `examples/scenarios/`). Anything else is an error.
- **Restricted dependencies** are the libraries that decide a terminal, a toolkit, a
  command line, a file format or a backend. Each may appear only in the crates that list
  it; every other library (`serde`, `thiserror`, `tracing`, `rand` ...) is free to use by
  the rules of ARCHITECTURE.md §10. The restricted libraries:
  <!-- restricted:begin -->
  `bevy`, `clap`, `crossterm`, `dirs`, `fluent-bundle`, `ratatui`, `serde_json`, `toml`, `tracing-subscriber`
  <!-- restricted:end -->
- A table lists what is **allowed**, not what is used: an edge can be added here before
  its first use.

## Who owns what

| Concern | Owner | Never in |
| ------- | ----- | -------- |
| The rules engine: tiles, the wall, hands and calls, the rules profiles (yaku, fu, payments), match flow and its event log, agents and the AI, the recording's data model (snapshots, validation, restore, playback) | `rrmj-core` | anything with IO, a clock, a file format or UI |
| Use cases: a match in play (seats, CPU pacing, decision timers, saving), resuming a save or a scenario, replay playback, the recordings library and scenario packs (IO on the directories it is given), the recordings' JSON format, the game preferences and their presets, the wording every frontend shares (event and outcome reports, labels); the ports (`Clock`) | `rrmj-app` | the core, the frontends (they call it) |
| Texts by key: Fluent, the language in use, the fallback to English, `t!` | `rrmj-i18n` | anything that reads a file (its `repo-texts` feature, for tests, is the exception) |
| `assets/`: where it is, its files' formats, checking them, what a release ships | `rrmj-assets` | the use cases, the design systems |
| The terminal's look (tokens: the themes; atoms; molecules), no domain logic | `rrmj-ratatui-ui` | it never sees `rrmj-core` or `rrmj-app` |
| The terminal frontend: the command line, config, settings, keybinds, logging, the loop and input, its screens, its widgets that know the domain | `rrmj-ratatui` | the core, the use cases, the design system |

**Headless first**: everything the game does runs without a UI (the engine and the use
cases), so the tests, the simulations and every frontend share it and behave the same. Every
frontend reads and writes the same config (`~/.config/rrmj/`) and data
(`~/.local/share/rrmj/`): a match saved in one opens in another.

## License

Every crate is GPL-3.0-only, the project's license, set once in the workspace's
`[workspace.package]` and shipped as the repository's [LICENSE](../LICENSE).
