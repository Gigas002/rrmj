# rrmj-bevy-infra

Bevy media IO for `rrmj`: SVG-to-`Image` rasterization (`resvg`), PNG loading, the default
`assets/media/` tile and seat-emblem catalog, and extensible user asset packs (`pack.toml`
overrides for custom tiles, table backgrounds, and per-seat character portraits).

It knows nothing of the rules engine (`rrmj-core`) or the use cases (`rrmj-app`), and every
non-Bevy crate stays completely free of it.

## Asset packs

Drop a pack directory into `assets/packs/<name>/` or `~/.local/share/rrmj/packs/<name>/`
(or pass `--pack /path/to/pack` to `rrmj-bevy`):

```toml
name = "My Parlour Pack"
author = "Player"
version = "0.1.0"
description = "Custom character portraits and tile faces"

[table]
host_portrait = "portraits/host.png"
background = "table/felt.png"

[seats]
human = "portraits/east_player.png"
east = "portraits/east.png"
south = "portraits/south.png"
west = "portraits/west.png"
north = "portraits/north.png"
```

Files under `<pack>/tiles/<id>.{png,svg}` override individual tile faces (`1m`, `5pr`,
`rd`, `back`, ...). Every path is validated to stay inside the pack directory.

May depend on: no workspace crates; restricted libraries `bevy`, `resvg`, `toml`
([crates/README.md](../README.md)).

License: GPL-3.0-only ([LICENSE](../../LICENSE)).
