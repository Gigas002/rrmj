# rrmj

Riichi mahjong in Rust: a rules engine, a terminal game (`rrmj-ratatui`), and a Bevy GUI
(`rrmj-bevy`) against CPU opponents with shared saves, replays, scenarios, hand
recommendations, a rules cheatsheet, and customizable asset packs.

![](examples/preview.png)

| Crate | What |
| ----- | ---- |
| [`rrmj-core`](crates/rrmj-core/README.md) | The rules engine, without IO ([the rules](docs/RULES.md)) |
| [`rrmj-app`](crates/rrmj-app/README.md) | What every frontend does with the engine: a match in play, saves, replays, scenarios |
| [`rrmj-i18n`](crates/rrmj-i18n/README.md) | The texts: Fluent, one language with English behind it |
| [`rrmj-assets`](crates/rrmj-assets/README.md) | The assets folder: loading it, and the tool that checks and ships it |
| [`rrmj-ratatui-ui`](crates/rrmj-ratatui-ui/README.md) | The terminal design system: the look and the reusable widgets |
| [`rrmj-ratatui`](crates/rrmj-ratatui/README.md) | The terminal game |
| [`rrmj-bevy-infra`](crates/rrmj-bevy-infra/README.md) | Bevy media IO: SVG tile rasterization, PNG loading, Live2D Cubism runtime (`mocari`), and user asset packs |
| [`rrmj-bevy-ui`](crates/rrmj-bevy-ui/README.md) | The Bevy design system: Traditional Riichi Parlour tokens, atoms, and molecules |
| [`rrmj-bevy`](crates/rrmj-bevy/README.md) | The Bevy GUI game |

How the crates fit together: [crates/README.md](crates/README.md).

## Install

Unpack a [release](https://github.com/Gigas002/rrmj/releases): the program `rrmj-ratatui`
and its `assets/` folder, which stay side by side. A package may put them apart and start
the game with `--assets`.

From source, naming the repository's assets:

```bash
cargo run --release -p rrmj-ratatui -- --assets assets
cargo run --release -p rrmj-bevy -- --assets assets
```

`cargo install` installs the program without its assets, so it too needs `--assets DIR`.

## Usage

```bash
rrmj-ratatui [--config PATH | --no-config] [--keybinds PATH] [--assets DIR] [--log-file PATH]
rrmj-bevy [--config PATH | --no-config] [--assets DIR] [--pack NAME|PATH] [--log-file PATH]
```

In `rrmj-ratatui`, `h` lists the keys in the game, and `?` opens the rules cheatsheet.
In `rrmj-bevy`, click tiles and buttons or play from the keyboard (`Left`/`Right` + `Enter`
to discard, `I` riichi, `T` tsumo, `R` ron, `P` pon, `C` chi, `K` kan, `Space`/`X` pass,
`Esc` pause).

## Asset packs & Live2D characters (GUI)

`rrmj-bevy` ships a pure-vector SVG tile set, default wind emblems, and pure-vector
calligraphy callout banners (`CHI!`, `PON!`, `KAN!`, `RIICHI!`, `RON!`, `TSUMO!`) under
`assets/media/` — keeping tracked assets 100% text-only with no binary files in git.
Players can drop custom packs (or GitHub Release asset archives) into
`~/.local/share/rrmj/packs/<name>/` (or pass `--pack PATH`) with a `pack.toml` manifest to
replace tile sprites, callout banners, display fonts (`.ttf`/`.otf`), table backgrounds, the
main-menu host portrait, per-seat portraits (PNG or SVG), and **animated Live2D Cubism 3/4/5
character models** (`.model3.json` / `.moc3` / `.motion3.json` / `.exp3.json`) with custom
call reactions, full-screen arcade cut-ins, and phrases (`Pon!`, `Chi!`, `Kan!`, `Riichi!`,
`Ron!`, `Tsumo!`).

Use the included `uv` helper script to package any existing Live2D model folder or generate
a model from a character image with `shino369/live2d-from-image`:

```bash
uv run scripts/live2d_pack.py package --model /path/to/MyChar.model3.json --out ~/.local/share/rrmj/packs/my-char
uv run scripts/live2d_pack.py run-skill --image portrait.png --out ~/.local/share/rrmj/packs/my-char
cargo run --release -p rrmj-bevy -- --assets assets --pack my-char
```

See [crates/rrmj-bevy-infra/README.md](crates/rrmj-bevy-infra/README.md) for the full
`pack.toml` format.

## Configuration

Defaults live in `$XDG_CONFIG_HOME/rrmj` (usually `~/.config/rrmj`) and are read when they
exist; `--config` and `--keybinds` name other files, which must exist. `--no-config` uses the
built-in defaults, and the Settings screen then saves nothing. A key the game doesn't know,
or a value out of range, is an error that names the file, the line and the key.

Nothing is logged unless `--log-file PATH` (or `log_file` in `config.toml`) names a file;
the log is appended there at `log_level`, never shown on the terminal the game draws on.

| File            | Purpose                                                                           |
| --------------- | --------------------------------------------------------------------------------- |
| `config.toml`   | Language, theme, rules profile, CPU difficulty, seat, timers, optional data directories |
| `keybinds.toml` | Terminal hotkey map (`global`, `menu`, `table`, `overlay`, `replay`, `scenarios` sections) |
| `bevy.toml`     | GUI preferences (`pack`, `reduced_motion`)                                        |

Annotated examples: [examples/config.toml](examples/config.toml),
[examples/keybinds.toml](examples/keybinds.toml). [examples/theme.toml](examples/theme.toml)
documents palette tokens for the built-in themes; custom theme files are not loaded yet.

**Data directories** (defaults under `$XDG_DATA_HOME/rrmj/`, usually `~/.local/share/rrmj/`):

| Directory     | Purpose                                                                               |
| ------------- | ------------------------------------------------------------------------------------- |
| `recordings/` | In-progress saves and finished replays (`game_status` filters which menu lists them) |
| `scenarios/`  | User scenario packs (import from the Scenarios menu or copy JSON here)                |
| `packs/`      | Optional GUI asset packs (`pack.toml`, custom tiles, backgrounds, seat portraits)     |

Every rrmj frontend shares these directories. The file format: [docs/REPLAY.md](docs/REPLAY.md).
Repository fixtures for CI and debug builds: [examples/scenarios/](examples/scenarios/).

## Exit codes

`0` on quitting (Ctrl-C included); `1` when the terminal fails or the
last match's replay can't be written; `2` for bad usage: an unknown flag, a config or
keybinds file that is wrong or can't be read, assets that are missing or wrong, or no terminal (standard input and output
must both be one). Errors print on one line, `error: ...`.

## 3rd-party contents

Cheatsheet designs are based on [Riichi Cheat Sheet](https://drive.google.com/drive/folders/18hxO5DMVAqxSNV9VvpjAg6YjyPVAMzyS)
