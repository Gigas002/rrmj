use crate::action::Action;
use crate::agent::PlayerSlot;
use crate::ai::{AiConfig, GameSetup};
use crate::error::Error;
use crate::event::Event;
use crate::game::{Game, GamePhase, RoundWind};
use crate::rules::{RulesConfig, RulesProfileId};
use crate::state::{HandState, SEAT_COUNT};

use super::Replay;
use super::apply::apply_events;
use super::snapshot::HandSnapshot;

/// The recording format this engine writes and reads (docs/REPLAY.md, Migration).
pub const FORMAT_VERSION: u32 = 3;

/// Whether a recording can be resumed or is a completed game session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[serde(rename_all = "snake_case")]
pub enum GameStatus {
    /// A match to play on: a save, or a scenario.
    InProgress,
    /// A match that ended: a replay.
    Finished,
}

/// Per-seat player binding stored in a recording.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PlayerSetup {
    /// Human or CPU.
    pub slot: PlayerSlot,
    /// A name to show for the seat, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// The CPU's settings; present when `slot` is CPU.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ai: Option<AiConfig>,
}

impl PlayerSetup {
    /// Seat `seat`'s entry from a match's `setup`.
    pub fn from_game_setup(setup: &GameSetup, seat: usize) -> Self {
        Self {
            slot: setup.slots[seat],
            display_name: None,
            ai: setup.ai_config_for(seat),
        }
    }

    /// The match setup for `players`, CPUs without settings of their own getting `default_ai`.
    pub fn to_game_setup(players: &[PlayerSetup; 4], default_ai: AiConfig) -> GameSetup {
        let mut slots = [PlayerSlot::Cpu; 4];
        let mut seat_ai = [None; 4];
        for (seat, player) in players.iter().enumerate() {
            slots[seat] = player.slot;
            seat_ai[seat] = player.ai;
        }
        GameSetup {
            slots,
            default_ai,
            seat_ai,
        }
    }
}

/// CI-only assertions for debug scenarios (`examples/scenarios/*.json`).
///
/// Ignored by the TUI and player-authored scenarios. See `docs/REPLAY.md`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RecordingAssertions {
    /// Actions that must be legal for the pending seat once restored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_legal_actions: Option<Vec<Action>>,
    /// Yaku the pending win must score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_yaku: Option<Vec<crate::scoring::Yaku>>,
}

/// Optional client-provided metadata for a recording.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RecordingMeta {
    /// A stable id the client gives it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recording_id: Option<String>,
    /// When it was first written (ISO-8601).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// When it was last written (ISO-8601).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// The client that wrote it, e.g. `rrmj 0.1.0`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_version: Option<String>,
    /// Its title, for lists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// What it shows, for lists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Tags for filtering lists, e.g. `chi`, `tsumo`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

/// Complete game save point — tiles, history, flow, and player setup.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GameRecording {
    /// Must be [`FORMAT_VERSION`].
    pub format_version: u32,
    /// The client's metadata.
    #[serde(flatten)]
    pub meta: RecordingMeta,
    /// The rules profile played.
    pub rules_profile: RulesProfileId,
    /// The rule options played; their profile must be `rules_profile`.
    pub rules_config: RulesConfig,
    /// The seed the walls are shuffled from.
    pub seed: u64,
    /// Each seat's player.
    pub players: [PlayerSetup; 4],
    /// The seat the human played, `0`-`3`, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub human_seat: Option<usize>,
    /// Pause between CPU steps in the TUI (milliseconds); client-only preference.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpu_step_delay_ms: Option<u64>,
    /// Per-turn thinking limit for draw/discard (ms); `0` = off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn_timer_ms: Option<u64>,
    /// Reaction window limit for chi/pon/ron/pass (ms); `0` = off.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        alias = "reaction_pass_delay_ms"
    )]
    pub response_timer_ms: Option<u64>,
    /// Whether it can be played on.
    #[serde(rename = "game_status", alias = "match_status")]
    pub game_status: GameStatus,
    /// The dealer's seat.
    pub dealer: usize,
    /// The round wind.
    pub round_wind: RoundWind,
    /// The hand within the round, from 1.
    pub kyoku: u8,
    /// Honba sticks.
    pub honba: u8,
    /// Each seat's score.
    pub scores: [i32; 4],
    /// Riichi sticks on the table between hands.
    pub table_riichi_sticks: u8,
    /// Hands dealt before the one in play (0 in the first).
    pub hand_index: u32,
    /// Whether the match is in play or ended.
    #[serde(rename = "game_phase", alias = "match_phase")]
    pub game_phase: GamePhase,
    /// The hand in play, as saved.
    pub hand: HandSnapshot,
    /// Every event of the match, in order.
    pub events: Vec<Event>,
    /// The last applied event's index.
    pub event_index: usize,
    /// CI-only checks for debug scenarios; absent in replays, saves, and player scenarios.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assertions: Option<RecordingAssertions>,
}

/// The most points a seat can have or owe in a recording.
const MAX_POINTS: u32 = 10_000_000;

/// The most honba or riichi sticks a recording can have.
const MAX_STICKS: u8 = 99;

impl GameRecording {
    /// Snapshot the current game for persistence or dev scenarios.
    pub fn capture(
        game: &Game,
        setup: &GameSetup,
        human_seat: usize,
        cpu_step_delay_ms: u64,
        turn_timer_ms: u64,
        response_timer_ms: u64,
        mut meta: RecordingMeta,
    ) -> Self {
        let events = game.events().to_vec();
        let event_index = events.len().saturating_sub(1);
        if meta.recording_id.is_none() {
            meta.recording_id = Some(format!("{event_index}-{}", game.seed()));
        }

        Self {
            format_version: FORMAT_VERSION,
            meta,
            rules_profile: game.config().profile,
            rules_config: game.config().clone(),
            seed: game.seed(),
            players: std::array::from_fn(|seat| PlayerSetup::from_game_setup(setup, seat)),
            human_seat: Some(human_seat),
            cpu_step_delay_ms: Some(cpu_step_delay_ms),
            turn_timer_ms: Some(turn_timer_ms),
            response_timer_ms: Some(response_timer_ms),
            game_status: if game.is_ended() {
                GameStatus::Finished
            } else {
                GameStatus::InProgress
            },
            dealer: game.dealer(),
            round_wind: game.round_wind(),
            kyoku: game.kyoku(),
            honba: game.honba(),
            scores: *game.scores(),
            table_riichi_sticks: game.table_riichi_sticks(),
            hand_index: game.hand_index(),
            game_phase: game.phase(),
            hand: game.hand().to_snapshot(),
            events,
            event_index,
            assertions: None,
        }
    }

    /// The actions the assertions require to be legal, if any.
    pub fn expected_legal_actions(&self) -> Option<&Vec<Action>> {
        self.assertions
            .as_ref()
            .and_then(|assertions| assertions.expected_legal_actions.as_ref())
    }

    /// The yaku the assertions require, if any.
    pub fn expected_yaku(&self) -> Option<&Vec<crate::scoring::Yaku>> {
        self.assertions
            .as_ref()
            .and_then(|assertions| assertions.expected_yaku.as_ref())
    }

    /// The match setup of its players; CPUs without settings take the first seat's that has
    /// some, or medium.
    pub fn game_setup(&self) -> GameSetup {
        let default_ai = self.players[0]
            .ai
            .or(self.players[1].ai)
            .or(self.players[2].ai)
            .or(self.players[3].ai)
            .unwrap_or(AiConfig::medium(self.seed));
        PlayerSetup::to_game_setup(&self.players, default_ai)
    }

    /// Checks the format version, the event index and the rules, and that the hand restores.
    ///
    /// # Errors
    ///
    /// [`Error::UnsupportedFormatVersion`], [`Error::InvalidRecording`], or the hand's own
    /// error when it doesn't restore.
    pub fn validate(&self) -> Result<(), Error> {
        if self.format_version != FORMAT_VERSION {
            return Err(Error::UnsupportedFormatVersion(self.format_version));
        }
        if self.event_index >= self.events.len() && !self.events.is_empty() {
            return Err(Error::InvalidRecording {
                detail: format!(
                    "event_index {} out of range for {} events",
                    self.event_index,
                    self.events.len()
                ),
            });
        }
        if self.rules_config.profile != self.rules_profile {
            return Err(Error::InvalidRecording {
                detail: "rules_profile does not match rules_config.profile".into(),
            });
        }
        let invalid = |detail: String| Err(Error::InvalidRecording { detail });
        if self.dealer >= SEAT_COUNT {
            return invalid(format!("dealer {} is not a seat (0-3)", self.dealer));
        }
        if self.dealer != self.hand.dealer {
            return invalid(format!(
                "dealer {} does not match hand.dealer {}",
                self.dealer, self.hand.dealer
            ));
        }
        if let Some(seat) = self.human_seat.filter(|&seat| seat >= SEAT_COUNT) {
            return invalid(format!("human_seat {seat} is not a seat (0-3)"));
        }
        if !(1..=4).contains(&self.kyoku) {
            return invalid(format!("kyoku {} is not 1-4", self.kyoku));
        }
        self.validate_points()?;
        self.hand.restore(self.rules_config.clone())?;
        Ok(())
    }

    /// Scores, honba and sticks far beyond any match's, which would overflow in play.
    fn validate_points(&self) -> Result<(), Error> {
        let invalid = |detail: String| Err(Error::InvalidRecording { detail });
        let rules = &self.rules_config;
        let scores = self.scores.iter().chain(&self.hand.scores);
        let mut points = scores
            .chain([&rules.starting_points])
            .chain(&rules.target_score);
        if let Some(points) = points.find(|points| points.unsigned_abs() > MAX_POINTS) {
            return invalid(format!("{points} points is out of range (±{MAX_POINTS})"));
        }
        for (name, count) in [
            ("honba", self.honba),
            ("hand.honba", self.hand.honba),
            ("table_riichi_sticks", self.table_riichi_sticks),
            ("hand.table_riichi_sticks", self.hand.table_riichi_sticks),
        ] {
            if count > MAX_STICKS {
                return invalid(format!("{name} {count} is more than {MAX_STICKS}"));
            }
        }
        Ok(())
    }

    /// Restore a live game from this save point.
    pub fn restore(&self) -> Result<Game, Error> {
        self.validate()?;
        let hand = HandState::from_snapshot(self.hand.clone(), self.rules_config.clone())?;
        Ok(Game::restore_from_hand(self, hand))
    }

    /// Replay events from the start through `index` (for regression / scenario tests).
    pub fn apply_until(&self, index: usize) -> Result<Game, Error> {
        if index >= self.events.len() {
            return Err(Error::InvalidRecording {
                detail: format!("apply_until index {index} >= {}", self.events.len()),
            });
        }
        let replay = Replay {
            rules_profile: self.rules_profile,
            rules_config: self.rules_config.clone(),
            seed: self.seed,
            events: self.events.clone(),
        };
        let mut game = Game::new(self.rules_config.clone(), self.seed)?;
        apply_events(&mut game, &replay.events, Some(index))?;
        Ok(game)
    }
}
