# rrmj-app

rrmj's use cases: everything a frontend does with the engine apart from drawing it and
reading input, shared by `rrmj-ratatui` and any later frontend, so none of them copies that
logic. It owns the IO the engine needs, on paths and values it is given (never a command
line, never a config file), the recordings' JSON format, and the **ports** frontends inject:
what a test can't use for real sits behind a small trait with a real implementation and a
hand-written fake (docs/ARCHITECTURE.md §7.7).

May depend on: `rrmj-core`, `rrmj-i18n` ([crates/README.md](../README.md)).

- [`clock`](src/clock/mod.rs): the `Clock` port, `SystemClock` and `ManualClock` (the fake
  tests drive).
- [`recordings`](src/recordings/mod.rs): the JSON format ([docs/REPLAY.md](../../docs/REPLAY.md))
  with its migrations; reading and writing a recording (atomically, or in the background);
  the `Library` of saves and replays in a directory.
- [`scenarios`](src/scenarios/mod.rs): scenario packs in a directory: listing, tags,
  loading from a path, importing.
- [`prefs`](src/prefs/mod.rs): `Timers`, a match's pacing (CPU delay, turn and response
  timers), with their presets and defaults; the difficulty cycle.
- [`setup`](src/setup/mod.rs): `MatchSetup`, a new match's seats and pacing.
- [`resume`](src/resume/mod.rs): `ResumeSetup`, the seat and pacing to resume a save or
  start a scenario with.
- [`decision`](src/decision/mod.rs): a seat's decision: `ActionMenu` (its legal actions,
  grouped), the action taken when it has no choice or its time runs out, `SeatTimer`.
- [`playback`](src/playback/mod.rs): `Playback`, a finished recording stepped through, by
  event or by hand, or played on its own at a pace on the clock it is given.
- [`session`](src/session/mod.rs): `Match`, a match in play: the CPU seats paced and the
  decision timers run on the clock it is given, the actions taken, saving, the replay
  written when it ends.
- [`text`](src/text/mod.rs): wording every frontend shows about a match: seat, difficulty
  and timer labels, an event in one line, a hand's outcome, the yaku and the
  limits, the ways a hand could win, a recording's label. The texts are Fluent messages
  (`assets/locales/<language>/game.ftl`).
- [`error`](src/error/mod.rs): `Error`, naming the file each failure concerns.

```rust,no_run
use rrmj_app::Library;
use rrmj_core::replay::GameStatus;

let library = Library::new("/home/me/.local/share/rrmj/recordings".into());
for save in library.list(GameStatus::InProgress)? {
    println!("{}: {}", save.label, save.detail);
}
# Ok::<(), rrmj_app::Error>(())
```

License: GPL-3.0-only ([LICENSE](../../LICENSE)).
