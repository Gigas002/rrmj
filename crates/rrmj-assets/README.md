# rrmj-assets

What the game reads from its `assets/` folder: finding it, reading it, checking it. The
folder is outside the program, so a text can be changed without building anything, and a
release ships both.

```text
assets/locales/<language>/*.ftl     the texts (Fluent; read by rrmj-i18n)
assets/cheatsheet/<language>.toml   the rules cheatsheet
assets/media/...                    GUI media (SVG tiles, seat emblems, fonts)
assets/packs/<name>/...             optional GUI asset packs
```

- [`assets`](src/assets/mod.rs): `Assets`, the folder a player names or the one beside the
  program, its languages and their texts, with English behind each.
- [`cheatsheet`](src/cheatsheet/mod.rs): `Cheatsheet`, what the rules cheatsheet holds; how it
  is drawn is the frontend's.
- [`check`](src/check/mod.rs): reads all of it as a game would, and compares every
  translation with English. It reports everything that is wrong, each with its file.
- [`ship`](src/ship/mod.rs): checks, then copies the files a game reads into a new folder.

The tool (feature `tool`, on by default; a frontend turns it off):

```sh
cargo run -p rrmj-assets -- check assets        # en: 214 of 214 texts
cargo run -p rrmj-assets -- build assets out    # the same, and out/ is what a release ships
```

It exits 0 when all is right, 1 when something is wrong (one `error: ...` line each) and 2
for bad usage.

**A translation** is a folder beside `en` with the same keys: start with a copy of a file,
translate the text after each `=`, keep the `{ $names }`, and run `check`. What it lacks shows
in English, and so does the cheatsheet until `cheatsheet/<language>.toml` is there.

May depend on: `rrmj-i18n` ([crates/README.md](../README.md)).

License: GPL-3.0-only ([LICENSE](../../LICENSE)).
