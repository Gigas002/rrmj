# rrmj-core

The riichi mahjong rules engine, without IO: tiles and the wall, hands and calls, the rules
profiles (yaku, fu, limits, payments), a hand's state machine and a whole match with its
event log, the agents that choose actions (the AI behind the `ai` feature), and the
recording's data model: snapshots, validation, restoring a match, and stepping through a
finished one. The rules it implements are [docs/RULES.md](../../docs/RULES.md).

What it may depend on: [crates/README.md](../README.md).

| Module | What |
| ------ | ---- |
| `tile` | `Tile`, `TileKind`, red fives, the 136-tile set |
| `wall` | The shuffled wall from a seed, the dead wall, dora indicators |
| `hand` | Concealed tiles and melds (`Meld`, `MeldKind`) |
| `action` | What a seat can do: `Action`, `KanIntent` |
| `state` | One hand: phases, legal actions, calls and reactions, furiten, wins and draws |
| `rules` | `RulesProfile` and the standard profile: yaku, fu, scores, dora, recommendations |
| `scoring` | `ScoringResult`, `Yaku`, `WinType` and their labels |
| `game` | A match: hands in order, honba and sticks, `Game::step` with agents, the end |
| `event` | `Event`: the match's log, one entry per thing that happened |
| `agent` | `Agent`, `PlayerSlot`, `PlayerView` (what one seat may see) |
| `ai` | Easy, medium and hard CPU agents (`ai` feature) |
| `replay` | Snapshots and replays; with `serde`, `GameRecording` and `RecordingPlayer` |
| `error` | `Error` |

| Feature | Default | What |
| ------- | ------- | ---- |
| `ai` | no | The CPU agents and `GameSetup` |
| `serde` | no | `serde` derives for recordings (`GameRecording` ...); implies `ai` |
| `test-util` | no | Gates no code yet: kept or dropped by the audit (docs/AUDIT.md §9.5) |

License: GPL-3.0-only ([LICENSE](../../LICENSE)).
