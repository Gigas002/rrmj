# Audit

A whole-application audit of rrmj, begun 2026-11-09 from `64e6323` and finished 2026-12-23,
in six parts: bugs (§2), performance (§3), security and robustness (§4), usability (§5),
code quality, tests and project hygiene (§6), and architecture and layers (§7, against
ARCHITECTURE.md and crates/README.md). §8 lists what was left open or not checked, and §9 is
the checklist to re-run the audit.

Each finding says what was found, how serious it is, and what was done: **fixed** (with
the commit), **accepted** (with the reason), or **OK** (checked, nothing to do). Every fix
is its own commit, with a regression test where one can be written.

Severity: **high** (a wrong rules result, a crash in normal use, lost or broken saves),
**medium** (wrong behavior in a reachable case, a crash from a hand-edited file, an ignored
setting, AI that obviously misplays), **low** (hardening, polish, or needs an unusual setup).

The audit had its own plan, in parts numbered §1 to §11, and parts 1 to 3 (baseline, rules,
gameplay) were reported there before the layered restructure. That text, with the 49
findings of those parts and how each was checked, is `git show 9648289:docs/AUDIT.md`;
DECISIONS.md and older commits cite its section numbers. This report sums those parts up
and covers the rest in full.

## 1. Method

- **Simulation**: `crates/rrmj-core/tests/simulation.rs` plays seeded matches of CPU and
  random seats and checks, after every action, that it was legal and that tiles and points
  are conserved. 2000 matches for part 2; 600 more at the end, after the fixes below.
- **Mutated files**: about 120,000 copies of the 50 bundled scenarios with one to three
  values changed, each loaded, restored, played on and replayed; the last 52,000, after
  the fixes, without a panic.
- **AI ladder**: 400 seeded matches per pairing, counting places, wins, deal-ins.
- **By hand**: the program in a private tmux server with a temporary `HOME`, at 60x16,
  80x24 and 100x30; never the real config or saves.
- **Each fix's test** was run without the fix and failed, except where the table says so.

## 2. Bugs

| Area | Finding | Status |
| ---- | ------- | ------ |
| Rules, gameplay (parts 1-3) | 16 high and 16 medium findings fixed, among them wins without a yaku, broken kans, points not conserved and riichi never offered. | Fixed before the restructure; what was left then is below or in §8 |
| Chankan | The robbed tile was in no hand and no river: 135 tiles, so the replay of a match whose last hand ended on one was refused when opened. Found by the simulation, 1 match in 400. | Fixed, high (`93cf826`) |
| Furiten | Only some waits, not a called discard, and not a pass on a yakuless wait, made a hand furiten. | Fixed, high (`8b59fc0`) |
| Tenpai | Four of a kind counted as two pairs of chiitoitsu when tenpai was tested. | Fixed, medium (`e365147`) |
| Recommendations | In riichi they counted the ura dora, hidden until the win. | Fixed, medium (`e2f2ec8`) |
| AI: tiers | Hard and Medium discarded and defended alike: one Hard against three Medium placed 2.50 on average, exactly chance. Hard now weighs dora, folds cheap hands and doesn't open its hand against a riichi: place **2.50 → 2.28**, deal-in **16.0 % → 11.8 %** of hands. | Fixed, medium (`c08094a`) |
| AI: calls | CPUs called into hands that could never win for want of a yaku. | Fixed, medium (`4f7de50`) |
| AI: defence | A folding CPU preferred other tiles to genbutsu, and didn't see the discards that had been called. | Fixed, medium (`66f1dc0`, `9fffb69`) |
| AI: fairness | `PlayerView`, all an agent gets, holds its own tiles and what the table shows. | OK |
| Keys | A key bound to several actions did one or another by the run's hash order. | Fixed, medium (`10f59a3`) |
| Finished replay | Written on a detached thread: a failure showed nowhere, and quitting at once could cut it short. | Fixed, medium (`9648289`) |
| Recording without an id | `x.rrmj.json` was saved again as `x.rrmj.rrmj.json`. | Fixed, low (`440af80`) |
| Panics | Every `expect` and `panic!` outside tests read again: each holds by construction (an agent is asked only with a legal action, a CPU seat has an AI) or behind `validate`. | OK |
| Terminal sizes | Every screen, dialog and overlay a key opens, at six sizes from 200x60 to 1x1. | OK, test added (`912bcd8`) |
| Ctrl-C | In a match: exit 0, the screen restored. | OK |

## 3. Performance

Release builds, 12 threads, Linux.

| Area | Finding | Status |
| ---- | ------- | ------ |
| AI decisions | Medium **210 → 8.1 µs**, Hard **238 → 8.3 µs** (median); worst case **119 → 1.3 ms** and **83 → 1.5 ms**, the same choices over 12 matches. With the stronger Hard: 11 µs median both, the slowest of 55,000 4 ms in one run and 13 ms in another. | Fixed, medium (`865f5b2`) |
| Win and tenpai checks | 24 matches: **17.9 → 5.4 s** of CPU, the same event logs. | Fixed, medium (`49b58d0`) |
| Tests | The engine is built with `opt-level = 1` in dev builds; its unit tests take 5 s (73 s at the baseline). | Fixed, low (`36fe2a0`) |
| Recommendations | 0.02 ms median, 0.23 ms worst of 1,632 positions. | OK |
| Replay | Seeking replays from the first event: 0.14 ms at worst to the end of a 1,550-event match. | OK |
| Library | 1000 finished matches (139 KB each) list in 0.8 s, on the drawing thread. | Accepted, low: 100 take 80 ms |
| Idle | 0.7 % of one core at the table, waiting for the player; 5 MB resident. | OK |

Not measured: scoring on its own, and time to the first frame.

## 4. Security and robustness

| Area | Finding | Status |
| ---- | ------- | ------ |
| Recording: positions | A seat past 3, a kakan without its pon or a reaction in the wrong phase loaded and then panicked. | Fixed, medium (`a469bf3`) |
| Recording: numbers | Scores, sticks and draw counts at their type's limit overflowed in play: a panic in a debug build, nonsense in a release one. | Fixed, medium (`764bad5`) |
| Recording: paths | A scenario's `recording_id` could place its replay outside the library. | Fixed, medium (`581773d`) |
| Listings | A pipe in the scenarios directory froze the game; a file of any size was read whole. Now regular files up to 64 MiB. | Fixed, medium (`c85152c`) |
| Config writes | Truncated and then written. Now replaced whole, as recordings are; a link stays a link. | Fixed, medium (`ea4e932`; no test simulates a crash) |
| XDG | An empty `XDG_CONFIG_HOME` put the config into the working directory. | Fixed, low (`474d04f`) |
| Terminal escapes | Control characters in a title from a file aren't drawn: ratatui drops them. | OK, test added (`c1c8800`) |
| Dependencies | `cargo deny check` (advisories, bans, licenses, sources) passes, in CI too. `cargo audit` reads the same advisories and wasn't run. | OK |

## 5. Usability

| Area | Finding | Status |
| ---- | ------- | ------ |
| Own hand | Cut off once the river had a line: at 100x30, and at 80x24 from the deal. It now always shows, down to 60x16 by hand, and the other panels give way. | Fixed, high (`3bdff86`) |
| Red fives | `5pr7p` read two ways; tiles are now spaced. | Fixed, low (`3bdff86`) |
| Short terminals | Long lists, dialogs, their key hints and the replay's log were cut off. | Fixed, medium (`cf0199d`, `c43c7f5`, `af11874`; the last two's tests weren't run without the fix) |
| Keys | Scrolling, replay and scenario keys were fixed. All can be bound, and the help lists them by screen. | Fixed, medium (`ad46bda`) |
| Seats | Named by their starting wind for the whole match, or by raw number; the final scores had no places. | Fixed, medium (`4a5c222`; test not run without the fix) |
| New game | The form opened on a seat, marked two entries, and had a switch that did nothing. | Fixed, medium (`8ea855e`; test not run without the fix) |
| Timers in the config | A value that is no preset became the default without a word. Now an error that lists the presets. | Fixed, medium (`da35bfd`) |

## 6. Code quality, tests and hygiene

| Area | Finding | Status |
| ---- | ------- | ------ |
| Coverage | 90.3 % of lines at the end (`scripts/coverage.sh`, with the system's LLVM tools); not measured at the base. | OK |
| Gates | The quick gate before the commits, except six early ones (`a469bf3` to `49b58d0`), which had only their own tests until the next gate passed on the whole. The full run at the end passes, all 13. It had not run since the restructure's end: before it, the debug menu's tests hadn't compiled since `4a5c222`, unseen by the quick gate. | Fixed, low (`cf555d0`) |
| Flaky tests | `scripts/stress.sh 20` at the end: 7 test binaries, no failures. The script itself skipped a crate whose tests didn't build, and said nothing. | Fixed, low (`07d6984`) |
| Random tests | Tests that start a match took its seed from the clock. | Fixed, low (`9dad1f9`) |
| Unused | `ScoreDelta`, three yaku never built and the empty feature `test-util`. | Fixed, low (`a160804`) |
| Docs | Old names (`match_status`, `MatchRecording`), test files that are gone, no crate example. | Fixed, low (`f8d98de`, `d4f315f`) |

## 7. Architecture and layers

| Area | Finding | Status |
| ---- | ------- | ------ |
| Crate rules | `scripts/check_crates.py` passes with no exceptions. | OK |
| Domain | No IO, clock or file format in `rrmj-core`; it still words some of what a frontend shows (§8). | Accepted, low |
| Use cases | Reading and writing files is in one place, `rrmj_app::files`, the config's write included. | Fixed, low (`c85152c`, `ea4e932`) |
| UI | Screens as state, view model and view since the restructure. | OK |
| Ports and fakes | Time, keys and now a match's seed are injected. | OK |

## 8. Left open

For the user to decide:

- **Easy never wins.** It plays at random: it wins 0.1 % of hands against a Medium, and one
  Medium came first in all 400 matches against three. That is what `examples/config.toml`
  promises, but it isn't much of an opponent. A discard by shanten with frequent mistakes
  and no calls would lose without being idle.
- **A furiten indicator.** The table doesn't tell the player that they are furiten.

Known and not fixed:

- **Riichi on a ronned tile** still costs the stick; standard play voids it (RULES.md says
  so). It needs the stick deferred, live and in replays.
- **SIGTERM** ends the program without restoring the terminal, and loses the match.
- **The Settings screen** rewrites `config.toml`: comments in it are lost.
- **The log** is appended to without limit; there is none unless asked for.
- **Scenario assertions** can't say that an action must be absent.
- **Wording in the engine** (`Yaku::label`, `yaku_lines`, the recommendations' lines) belongs
  in `rrmj-app`'s `text/`, and several of the engine's modules are flat files without a
  folder of their own.
- **`rrmj-ratatui`'s feature `ai`** changes nothing: recordings need the engine's `ai`.
- **`calls::kamicha`** returns the seat after the discarder; its name reads backwards.

Not checked:

- The themes on a light background and with `NO_COLOR`.
- The feature matrix against the old plan, item by item, and RULES.md against the engine
  again after part 2's rewrite.
- An hour-long session, and a full disk.

## 9. Re-running the audit

```sh
scripts/gates.sh
scripts/stress.sh 20
scripts/coverage.sh
RRMJ_SIM_GAMES=600 cargo test --release -p rrmj-core --features ai,serde \
    --test simulation -- --ignored --nocapture     # about a minute
```

The ladder, the file mutations and the timings of §3 came from throwaway programs on the
public API of `rrmj-core` and `rrmj-app`: play seeded matches with `CpuAgent`, count the
events, and time `Agent::decide`, `Game::recommendations`, `RecordingPlayer::seek` and
`Library::list`.
