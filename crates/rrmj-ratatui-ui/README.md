# rrmj-ratatui-ui

rrmj's terminal design system, on `ratatui`: the look and the reusable widgets. **No domain
logic**: it depends on no workspace crate, and every widget takes plain values (a label, a
number, a tile as its text and how it stands out), so it is tested on its own. The frontend
(`rrmj-ratatui`) builds its widgets and screens from it.

May depend on: no workspace crate; restricted libraries: `ratatui`
([crates/README.md](../README.md)).

Three levels, each built only from those below it (docs/ARCHITECTURE.md §4.1), every
component in a folder of its own with its tests:

| Level | Module | What |
| ----- | ------ | ---- |
| tokens | `tokens::theme` | `Theme`: the palettes (`default`, `high-contrast`) and their styles |
| | `tokens::tone` | `Tone`: what text means (hint, riichi, danger…), which the theme styles |
| atoms | `atoms::tile` | one tile, `5pr`, coloured and emphasised (`Emphasis`) |
| | `atoms::label` | text in a tone |
| | `atoms::hint` | one key hint, `q quit`; muted when the key can't be used |
| | `atoms::badge` | a marker after a name, ` RIICHI`, in its tone, blinking while it pulses |
| | `atoms::menu_item` | one menu entry, `> Start game` |
| | `atoms::field` | one setting, `Turn timer: 30 s` |
| | `atoms::meter` | a labelled bar, `Wall ████░░ 52` |
| | `atoms::text_input` | text being typed, with a cursor |
| molecules | `molecules::dialog` | a centred, bordered, titled box over a cleared area |
| | `molecules::flow` | pieces one after the other, wrapped whole onto the next line |
| | `molecules::menu` | menu entries, the cursor on one |
| | `molecules::form` | fields, then a confirm entry |
| | `molecules::hints` | the hints line, hints dropped whole when there is no room |
| | `molecules::tile_row` | tiles in a row after a label, spaced so a red five (`5pr`) reads as one tile; or wrapped to a width |
| | `molecules::scroll_view` | a dialog showing a window of its lines; the window that shows a list's cursor |

Anything bigger knows the game (a seat's panel, the table): it is a widget in the frontend,
built from these. Paths name the level (`rrmj_ratatui_ui::atoms::tile::TileFace`); the crate
root re-exports nothing.

License: GPL-3.0-only ([LICENSE](../../LICENSE)).
