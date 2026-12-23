//! A whole match: hands in order, the round wind, honba and riichi sticks,
//! [`Game::step`] with the seats' agents, and its end.

mod step;
mod trigger;
mod types;

#[cfg(test)]
mod tests;

pub use step::StepResult;
pub use trigger::AbortiveTrigger;
pub use types::{AbortiveDrawKind, GameLength, GamePhase, HandOutcome, RoundWind};

use rand::SeedableRng;
use rand::rngs::StdRng;

use crate::Error;
use crate::action::Action;
use crate::event::Event;
use crate::rules::flow::advance_after_hand;
use crate::rules::{RulesConfig, RulesRegistry};
use crate::state::{HandEndReason, HandState};
use crate::wall::Wall;

/// Multi-hand game session with round progression, honba, and renchan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Game {
    config: RulesConfig,
    seed: u64,
    dealer: usize,
    round_wind: RoundWind,
    kyoku: u8,
    honba: u8,
    scores: [i32; 4],
    table_riichi_sticks: u8,
    hand: HandState,
    phase: GamePhase,
    hand_index: u32,
    events: Vec<Event>,
}

impl Game {
    /// A match under `config`, every wall shuffled from `seed`: East 1, seat 0 dealing, the
    /// first hand dealt.
    ///
    /// # Errors
    ///
    /// A deal that fails, which a valid config never makes.
    pub fn new(config: RulesConfig, seed: u64) -> Result<Self, Error> {
        let scores = [config.starting_points; 4];
        let mut wall = Wall::new(&config, hand_rng(seed, 0));
        let deal = wall.deal(0)?;
        let hand = HandState::from_deal_with_carry(wall, deal, config.clone(), scores, 0, 0);

        let mut game = Self {
            config,
            seed,
            dealer: 0,
            round_wind: RoundWind::East,
            kyoku: 1,
            honba: 0,
            scores,
            table_riichi_sticks: 0,
            hand,
            phase: GamePhase::InHand,
            hand_index: 0,
            events: Vec::new(),
        };
        game.record_events(game.start_events());
        Ok(game)
    }

    /// The rules it is played by.
    pub const fn config(&self) -> &RulesConfig {
        &self.config
    }

    /// The seed its walls are shuffled from.
    pub const fn seed(&self) -> u64 {
        self.seed
    }

    /// The dealer's seat.
    pub const fn dealer(&self) -> usize {
        self.dealer
    }

    /// The round wind.
    pub const fn round_wind(&self) -> RoundWind {
        self.round_wind
    }

    /// The hand within the round, from 1.
    pub const fn kyoku(&self) -> u8 {
        self.kyoku
    }

    /// Honba sticks.
    pub const fn honba(&self) -> u8 {
        self.honba
    }

    /// Each seat's score.
    pub fn scores(&self) -> &[i32; 4] {
        &self.scores
    }

    /// Whether the match is in play or ended.
    pub const fn phase(&self) -> GamePhase {
        self.phase
    }

    /// The hand in play.
    pub fn hand(&self) -> &HandState {
        &self.hand
    }

    /// Up to `limit` ways `seat`'s hand could win, best first.
    pub fn recommendations(&self, seat: usize, limit: usize) -> Vec<crate::rules::Recommendation> {
        crate::rules::recommendations(self.hand(), seat, self.config(), limit)
    }

    /// Every event so far, in order.
    pub fn events(&self) -> &[Event] {
        &self.events
    }

    /// Riichi sticks on the table.
    pub const fn table_riichi_sticks(&self) -> u8 {
        self.table_riichi_sticks
    }

    /// Hands dealt before this one.
    pub const fn hand_index(&self) -> u32 {
        self.hand_index
    }

    /// Whether the match has ended.
    pub fn is_ended(&self) -> bool {
        self.phase == GamePhase::Ended
    }

    /// Reconstruct a game from a validated recording hand snapshot.
    #[cfg(feature = "serde")]
    pub(crate) fn restore_from_hand(
        recording: &crate::replay::GameRecording,
        mut hand: HandState,
    ) -> Self {
        hand.set_round_wind(recording.round_wind);
        Self {
            config: recording.rules_config.clone(),
            seed: recording.seed,
            dealer: recording.dealer,
            round_wind: recording.round_wind,
            kyoku: recording.kyoku,
            honba: recording.honba,
            scores: recording.scores,
            table_riichi_sticks: recording.table_riichi_sticks,
            hand,
            phase: recording.game_phase,
            hand_index: recording.hand_index,
            events: recording.events.clone(),
        }
    }

    /// Events emitted when the first hand is dealt (for callers that need the log).
    pub fn start_events(&self) -> Vec<Event> {
        vec![
            Event::Dealt {
                dealer: self.dealer,
            },
            Event::HandStarted {
                dealer: self.dealer,
                round_wind: self.round_wind,
                kyoku: self.kyoku,
                honba: self.honba,
            },
        ]
    }

    /// Plays `action` for `seat`; when it ends the hand, settles it and deals the next or
    /// ends the match. Returns what happened, and adds it to the log.
    ///
    /// # Errors
    ///
    /// [`Error::GameEnded`] after the end; what the hand refuses ([`HandState::apply`]).
    pub fn apply_action(&mut self, seat: usize, action: Action) -> Result<Vec<Event>, Error> {
        if self.phase == GamePhase::Ended {
            return Err(Error::GameEnded);
        }

        let mut events = self.hand.apply(seat, action)?;
        // Keep match scores current within the hand (riichi sticks), as
        // replay does after every event.
        self.sync_scores_from_hand();
        if self.hand.is_ended() {
            events.extend(self.finish_hand()?);
        }
        self.record_events(events.clone());
        Ok(events)
    }

    /// For a game restored from a snapshot taken after its hand ended but
    /// before the match moved on (scenario fixtures): settle that hand as
    /// live play would, then deal the next hand or end the match. Returns
    /// the new events; does nothing while the hand is still being played.
    pub fn finish_restored_hand(&mut self) -> Result<Vec<Event>, Error> {
        if self.phase != GamePhase::InHand || !self.hand.is_ended() {
            return Ok(Vec::new());
        }
        let events = self.finish_hand()?;
        self.record_events(events.clone());
        Ok(events)
    }

    pub(crate) fn hand_mut(&mut self) -> &mut HandState {
        &mut self.hand
    }

    pub(crate) fn sync_scores_from_hand(&mut self) {
        self.scores = *self.hand.scores();
    }

    pub(crate) fn assert_hand_metadata(
        &self,
        dealer: usize,
        round_wind: RoundWind,
        kyoku: u8,
        honba: u8,
    ) -> Result<(), Error> {
        if self.dealer != dealer
            || self.round_wind != round_wind
            || self.kyoku != kyoku
            || self.honba != honba
        {
            return Err(Error::ReplayMismatch {
                detail: "hand metadata mismatch",
            });
        }
        Ok(())
    }

    pub(crate) fn begin_hand_from_event(
        &mut self,
        dealer: usize,
        round_wind: RoundWind,
        kyoku: u8,
        honba: u8,
    ) -> Result<(), Error> {
        self.dealer = dealer;
        self.round_wind = round_wind;
        self.kyoku = kyoku;
        self.honba = honba;
        self.hand_index += 1;
        let (hand, _) = self.deal_hand()?;
        self.hand = hand;
        self.phase = GamePhase::InHand;
        Ok(())
    }

    pub(crate) fn end_with_scores(&mut self, scores: [i32; 4]) {
        self.scores = scores;
        self.phase = GamePhase::Ended;
    }

    fn record_events(&mut self, events: Vec<Event>) {
        self.events.extend(events);
    }

    fn finish_hand(&mut self) -> Result<Vec<Event>, Error> {
        self.scores = *self.hand.scores();
        let outcome = hand_outcome(self.hand.end_reason());
        let profile = RulesRegistry::get(self.config.profile)?;
        let dealer_tenpai = profile.is_tenpai(self.hand.hand(self.dealer), &self.config);

        let riichi_sticks = self.hand.table_riichi_sticks();
        let (dealer, honba, round_wind, kyoku) = advance_after_hand(
            self.dealer,
            self.honba,
            self.round_wind,
            self.kyoku,
            outcome.clone(),
            dealer_tenpai,
        );
        let renchan = dealer == self.dealer;

        if profile.game_flow().is_game_over(
            self.round_wind,
            self.kyoku,
            self.dealer,
            renchan,
            &self.scores,
            &self.config,
        ) {
            // Riichi sticks still on the table go to first place.
            if !matches!(outcome, HandOutcome::Win { .. }) {
                let top = crate::rules::flow::placement_order(&self.scores)[0];
                self.scores[top] += i32::from(riichi_sticks) * 1_000;
            }
            self.table_riichi_sticks = 0;
            self.phase = GamePhase::Ended;
            return Ok(vec![Event::GameEnded {
                scores: self.scores,
            }]);
        }

        self.table_riichi_sticks = match outcome {
            HandOutcome::Win { .. } => 0,
            _ => riichi_sticks,
        };

        self.dealer = dealer;
        self.honba = honba;
        self.round_wind = round_wind;
        self.kyoku = kyoku;
        self.hand_index += 1;

        let (hand, start_events) = self.deal_hand()?;
        self.hand = hand;
        self.phase = GamePhase::InHand;
        Ok(start_events)
    }

    fn deal_hand(&self) -> Result<(HandState, Vec<Event>), Error> {
        let mut wall = Wall::new(&self.config, hand_rng(self.seed, self.hand_index));
        let deal = wall.deal(self.dealer)?;
        let mut hand = HandState::from_deal_with_carry(
            wall,
            deal,
            self.config.clone(),
            self.scores,
            self.honba,
            self.table_riichi_sticks,
        );
        hand.set_round_wind(self.round_wind);
        let events = vec![
            Event::Dealt {
                dealer: self.dealer,
            },
            Event::HandStarted {
                dealer: self.dealer,
                round_wind: self.round_wind,
                kyoku: self.kyoku,
                honba: self.honba,
            },
        ];
        Ok((hand, events))
    }
}

fn hand_rng(seed: u64, hand_index: u32) -> StdRng {
    StdRng::seed_from_u64(seed.wrapping_add(hand_index as u64))
}

fn hand_outcome(reason: Option<HandEndReason>) -> HandOutcome {
    match reason {
        Some(HandEndReason::Win { winners }) => HandOutcome::Win {
            winners: winners.clone(),
        },
        Some(HandEndReason::ExhaustiveDraw) => HandOutcome::ExhaustiveDraw,
        Some(HandEndReason::AbortiveDraw(kind)) => HandOutcome::AbortiveDraw(kind),
        None => HandOutcome::ExhaustiveDraw,
    }
}
