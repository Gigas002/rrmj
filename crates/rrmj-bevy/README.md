# rrmj-bevy

The Bevy GUI frontend for `rrmj`: Traditional Riichi Parlour presentation built from
`rrmj-bevy-ui` and `rrmj-bevy-infra` over the shared `rrmj-app` use cases and `rrmj-core`
rules engine.

It shares `~/.config/rrmj/config.toml` and `~/.local/share/rrmj/` (`recordings/`,
`scenarios/`, `packs/`) with `rrmj-ratatui`: a match saved in either frontend opens in the
other. GUI-specific preferences (active asset pack, reduced motion) live in
`~/.config/rrmj/bevy.toml`. Custom packs can supply animated Live2D Cubism characters
(`.model3.json` / `.moc3`) for the Main Menu host and every table seat, reacting with
distinct per-call motions, expressions, procedural animations, speech bubbles, and
full-screen arcade cut-in overlays on calls, riichi, and wins.

```sh
cargo run -p rrmj-bevy -- --assets assets
cargo run -p rrmj-bevy -- --assets assets --pack my-pack
cargo run -p rrmj-bevy --example preview
```

Architecture (docs/ARCHITECTURE.md §4.1):

- `cli/`, `config/`, `settings/`, `logger/`, `error/`: command line, strict TOML config,
  single-resolver `Settings`, file-only logging, exit codes (0 / 1 / 2).
- `screens/<name>/`: `mod.rs` (Bevy state/plugin/input), `view_model/` (pure struct builder,
  tested without Bevy), `view/` (spawns `rrmj-bevy-ui` atoms and molecules).
- `widgets/<name>/`: domain-aware table widgets built from `rrmj-bevy-ui`.

What it may depend on: [crates/README.md](../README.md).

License: GPL-3.0-only ([LICENSE](../../LICENSE)).
