# rrmj-i18n

The texts a player reads, in [Fluent](https://projectfluent.org): one language at a time,
with English behind it for what it hasn't translated yet. It does no IO: `rrmj-assets`
reads the files of `assets/locales/`, a frontend installs them once, and every crate that
words something asks for it by key:

```rust,ignore
rrmj_i18n::install(assets.texts("en")?);
t!("pause-resume");                 // "Resume", a &'static str
t!("replay-hands", count = 3);      // "Hands in log: 3", a String
```

- [`texts`](src/texts/mod.rs): `Texts`, one language's messages, checked when they are read:
  Fluent's syntax, a key defined twice, a message without a text. Errors name the file and line.
- [`arg`](src/arg/mod.rs): what a message takes as an argument: text, or a whole number,
  which can choose a plural form.
- A key is a literal, so a test finds every one used in the workspace and checks that it
  exists with the arguments it is given, and that no text is unused.
- A key without a text shows itself.

The feature `repo-texts` is for other crates' `[dev-dependencies]`: their tests read the
repository's English texts without installing them.

May depend on: nothing of the workspace ([crates/README.md](../README.md)).

License: GPL-3.0-only ([LICENSE](../../LICENSE)).
