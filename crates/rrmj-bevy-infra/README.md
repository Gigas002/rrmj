# rrmj-bevy-infra

Bevy media IO for `rrmj`: SVG-to-`Image` rasterization (`resvg`), PNG loading, pure-Rust
Live2D Cubism 3/4/5 animation and rendering (`mocari`), the default `assets/media/` tile
and seat-emblem catalog, and extensible user asset packs (`pack.toml` overrides for custom
tiles, table backgrounds, static portraits, and Live2D character rigs with custom motions,
expressions, and callout phrases).

It knows nothing of the rules engine (`rrmj-core`) or the use cases (`rrmj-app`), and every
non-Bevy crate stays completely free of it.

## Asset packs & Live2D characters

Drop a pack directory into `assets/packs/<name>/` or `~/.local/share/rrmj/packs/<name>/`
(or pass `--pack /path/to/pack` to `rrmj-bevy`):

```toml
name = "My Parlour Pack"
author = "Player"
version = "0.1.0"
description = "Custom Live2D characters and tile faces"

[table]
host_character = "dealer"
background = "table/felt.png"
display_font = "fonts/DisplaySerif.ttf"

[seats]
human_character = "dealer"
east_character = "dealer"
south_character = "dealer"
west_character = "dealer"
north_character = "dealer"

[characters.dealer]
kind = "live2d"
model = "models/dealer/Dealer.model3.json"
portrait = "portraits/dealer_fallback.png"
scale = 1.0
offset_x = 0.0
offset_y = 0.0

[characters.dealer.motions]
idle = "models/dealer/motions/idle.motion3.json"
pon = "models/dealer/motions/pon.motion3.json"
riichi = "models/dealer/motions/riichi.motion3.json"

[characters.dealer.expressions]
ron = "models/dealer/expressions/happy.exp3.json"

[characters.dealer.phrases]
pon = "Pon!"
chi = "Chi!"
kan = "Kan!"
riichi = "Riichi!"
ron = "Ron!"
tsumo = "Tsumo!"
```

Files under `<pack>/tiles/<id>.{png,svg}` override individual tile faces (`1m`, `5pr`,
`rd`, `back`, ...), and files under `<pack>/callouts/<key>.{png,svg}` override full-screen
callout banners (`chi`, `pon`, `kan`, `riichi`, `ron`, `tsumo`). Static per-seat images
(`[seats] human/east/south/west/north`) continue to work alongside or as fallbacks for
Live2D rigs. Every declared path and every `.model3.json` reference is bounded by file size
and confined inside its pack/model root.

May depend on: no workspace crates; restricted libraries `bevy`, `mocari`, `resvg`, `toml`
([crates/README.md](../README.md)).

License: GPL-3.0-only ([LICENSE](../../LICENSE)).
