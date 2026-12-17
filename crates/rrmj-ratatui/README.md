# rrmj-ratatui

The terminal frontend: riichi mahjong against CPU opponents in a terminal, with saves,
replays and scenarios. It reads the command line, `~/.config/rrmj/config.toml` and
`keybinds.toml`, and draws the game with `ratatui`; `rrmj-ratatui --help` lists the flags.
How to play and configure it: the repository's [README](../../README.md).

| Feature | Default | What |
| ------- | ------- | ---- |
| `ai` | yes | CPU opponents; today always built, as `serde` implies it (docs/AUDIT.md §9.5) |
| `debug-menu` | no | A menu of the repository's debug scenarios (`examples/scenarios/`) |

What it may depend on: [crates/README.md](../README.md).

License: GPL-3.0-only ([LICENSE](../../LICENSE)).
