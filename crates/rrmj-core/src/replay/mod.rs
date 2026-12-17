//! Snapshots and replays: a match's state saved and restored, a recording checked,
//! and, with `serde`, [`GameRecording`] and [`RecordingPlayer`] to step through one.

mod apply;
mod snapshot;

#[cfg(feature = "serde")]
mod recording;

#[cfg(feature = "serde")]
mod player;

#[cfg(test)]
mod tests;

pub use snapshot::GameSnapshot;
#[cfg(feature = "serde")]
pub use snapshot::HandSnapshot;

#[cfg(feature = "serde")]
pub use player::RecordingPlayer;
#[cfg(feature = "serde")]
pub use recording::{
    FORMAT_VERSION, GameRecording, GameStatus, PlayerSetup, RecordingAssertions, RecordingMeta,
};

use crate::Error;
use crate::event::Event;
use crate::game::Game;
use crate::rules::{RulesConfig, RulesProfileId};

use apply::apply_events;

/// In-memory game history for regression and file export.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Replay {
    /// The rules profile played.
    pub rules_profile: RulesProfileId,
    /// The rule options played.
    pub rules_config: RulesConfig,
    /// The seed the walls are shuffled from.
    pub seed: u64,
    /// Every event, in order.
    pub events: Vec<Event>,
}

impl Replay {
    /// A replay of `events` from a match under `rules_config` shuffled from `seed`.
    pub fn new(
        rules_profile: RulesProfileId,
        rules_config: RulesConfig,
        seed: u64,
        events: Vec<Event>,
    ) -> Self {
        Self {
            rules_profile,
            rules_config,
            seed,
            events,
        }
    }

    /// The replay of `game` so far.
    pub fn from_game(game: &Game) -> Self {
        Self {
            rules_profile: game.config().profile,
            rules_config: game.config().clone(),
            seed: game.seed(),
            events: game.events().to_vec(),
        }
    }

    /// Rebuild game state by applying the recorded event log.
    pub fn apply_all(&self) -> Result<Game, Error> {
        let mut game = Game::new(self.rules_config.clone(), self.seed)?;
        apply_events(&mut game, &self.events, None)?;
        Ok(game)
    }

    /// The match's state after each event, the deal first: what a replay compares.
    ///
    /// # Errors
    ///
    /// An event that doesn't follow from the state before it.
    pub fn snapshots(&self) -> Result<Vec<GameSnapshot>, Error> {
        let mut game = Game::new(self.rules_config.clone(), self.seed)?;
        let mut out = vec![game.snapshot()];
        let mut hand_starts = 0usize;

        for (index, event) in self.events.iter().enumerate() {
            apply::apply_one_event(
                &mut game,
                event,
                self.events.get(index + 1),
                &mut hand_starts,
            )?;
            out.push(game.snapshot());
        }

        Ok(out)
    }
}
