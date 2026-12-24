# rrmj-bevy-ui

`rrmj`'s Bevy design system (Traditional Riichi Parlour), synced with the Penpot prototype.
**No domain logic**: it depends on no workspace crate, only `bevy`, and every component
takes plain values (strings, numbers, flags, optional image handles), so every atom and
molecule is tested headlessly on its own.

Three levels, each built only from those below it (docs/ARCHITECTURE.md §4.1), every
component in a folder of its own with sibling tests:

| Level | Module | What |
| ----- | ------ | ---- |
| tokens | `tokens::palette` | Parlour palette constants (felt, walnut, trim, ivory, gold, vermilion, jade) |
| | `tokens::metrics` | Spacing scale, radii, base canvas (1280×720), tile & avatar sizes |
| | `tokens::typography` | `Role` and `Theme` (installed font handles and type scale) |
| atoms | `atoms::text` | Styled text bundle from `Theme` and `Role` |
| | `atoms::button` | Focusable/clickable button (`ButtonKind`) + `Controls` focus/hover sync plugin |
| | `atoms::badge` | Pill badge (`DEALER`, `RIICHI`, `FURITEN`, `YOU`, neutral) |
| | `atoms::meter` | Progress bar with label (live wall meter, decision timer) |
| | `atoms::tile` | Mahjong tile card (`ImageNode` with styled ivory fallback, hover/selected lift) |
| | `atoms::speech_bubble` | Styled callout pill (`Pon!`, `Chi!`, `Kan!`, `Riichi!`, `Ron!`, `Tsumo!`) with tone palette |
| molecules | `molecules::dialog` | Centered walnut lacquer modal over a dimmed felt backdrop |
| | `molecules::menu_list` | Vertical list of menu buttons returning entities in focus order |
| | `molecules::form_row` | Label + value row (read-only or clickable/cyclable) |
| | `molecules::seat_card` | Seat nameplate with 48×48 custom portrait/avatar slot, score, and badges |
| | `molecules::character_stage` | Framed Live2D/portrait stage (`144×180` / `152×188`) paired with seat nameplate and speech bubble |
| | `molecules::callout_cutin` | Full-screen arcade cut-in overlay (`CHI!`, `PON!`, `KAN!`, `RIICHI!`, `RON!`, `TSUMO!`) with unique per-call animation & character close-up |

Paths name the level (`rrmj_bevy_ui::atoms::button::button`); the crate root re-exports
nothing.

May depend on: no workspace crate; restricted libraries: `bevy`
([crates/README.md](../README.md)).

License: GPL-3.0-only ([LICENSE](../../LICENSE)).
