use crate::game::{Game, GamePhase, RoundWind};
use crate::state::HandPhase;

#[cfg(feature = "serde")]
use crate::Error;
#[cfg(feature = "serde")]
use crate::hand::Hand;
#[cfg(feature = "serde")]
use crate::rules::RulesConfig;
#[cfg(feature = "serde")]
use crate::state::{HandEndReason, ReactionState};
#[cfg(feature = "serde")]
use crate::tile::Tile;
#[cfg(feature = "serde")]
use crate::wall::WallSnapshot;

/// Full in-hand tile and flow state at a save point.
#[cfg(feature = "serde")]
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct HandSnapshot {
    /// The dealer's seat.
    pub dealer: usize,
    /// The seat whose turn it is.
    pub current_actor: usize,
    /// The hand's phase.
    pub phase: HandPhase,
    /// Each seat's tiles: concealed and melds.
    pub hands: [Hand; 4],
    /// Each seat's discards, in order.
    pub discards: [Vec<Tile>; 4],
    /// Each seat's discards that another seat called (they still make it furiten).
    #[serde(default)]
    pub called_discards: [Vec<Tile>; 4],
    /// The wall as it stands.
    pub wall: WallSnapshot,
    /// The responses to a discard, while seats may still call it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reaction: Option<ReactionState>,
    /// The last discard and its seat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_discard: Option<(usize, Tile)>,
    /// Each seat's score.
    pub scores: [i32; 4],
    /// Which seats declared riichi.
    pub riichi: [bool; 4],
    /// Riichi sticks on the table.
    pub table_riichi_sticks: u8,
    /// Honba sticks.
    pub honba: u8,
    /// The tile the current seat last drew.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_draw: Option<Tile>,
    /// Each seat's first discard (for the four-winds abortive draw).
    pub first_discards: [Option<Tile>; 4],
    /// Whether the dealer hasn't discarded yet.
    pub is_dealer_first_turn: bool,
    /// Which seats passed a winning tile since their last turn.
    #[serde(default)]
    pub temporary_furiten: [bool; 4],
    /// Which riichi seats passed a winning tile (furiten for the rest of the hand).
    #[serde(default)]
    pub riichi_furiten: [bool; 4],
    /// Which riichi seats can still win ippatsu (voided by any call or kan).
    #[serde(default)]
    pub ippatsu_live: [bool; 4],
    /// Which seats declared double riichi.
    #[serde(default)]
    pub double_riichi: [bool; 4],
    /// Whether any chi, pon or open kan has resolved this hand (blocks double riichi).
    #[serde(default)]
    pub calls_made: bool,
    /// Whether the last draw was a kan's replacement tile.
    #[serde(default)]
    pub is_rinshan_draw: bool,
    /// Each seat's draws from the live wall (not the deal, not replacement tiles).
    #[serde(default)]
    pub live_draws: [u8; 4],
    /// Kuikae: plain tiles the caller may not discard right after chi/pon.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kuikae_forbidden: Vec<crate::tile::Tile>,
    /// How the hand ended, once it has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_reason: Option<HandEndReason>,
}

#[cfg(feature = "serde")]
impl HandSnapshot {
    /// The hand, played on under `config`.
    ///
    /// # Errors
    ///
    /// When the snapshot doesn't hold: tile counts, the wall, the phase.
    pub fn restore(&self, config: RulesConfig) -> Result<crate::state::HandState, Error> {
        crate::state::HandState::from_snapshot(self.clone(), config)
    }
}

/// Comparable game state for replay verification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameSnapshot {
    /// Whether the match is in play or ended.
    pub game_phase: GamePhase,
    /// Each seat's score.
    pub scores: [i32; 4],
    /// The dealer's seat.
    pub dealer: usize,
    /// The round wind.
    pub round_wind: RoundWind,
    /// The hand within the round, from 1.
    pub kyoku: u8,
    /// Honba sticks.
    pub honba: u8,
    /// The hand's phase.
    pub hand_phase: HandPhase,
    /// The seat whose turn it is.
    pub current_actor: usize,
    /// Each seat's concealed tile count.
    pub concealed_counts: [usize; 4],
    /// Each seat's discard count.
    pub discard_counts: [usize; 4],
    /// Each seat's meld count.
    pub meld_counts: [usize; 4],
}

impl Game {
    /// What a replay compares: the match's phase, scores, round, turn, and each seat's tile counts.
    pub fn snapshot(&self) -> GameSnapshot {
        let hand = self.hand();
        GameSnapshot {
            game_phase: self.phase(),
            scores: *self.scores(),
            dealer: self.dealer(),
            round_wind: self.round_wind(),
            kyoku: self.kyoku(),
            honba: self.honba(),
            hand_phase: hand.phase(),
            current_actor: hand.current_actor(),
            concealed_counts: std::array::from_fn(|s| hand.hand(s).concealed().len()),
            discard_counts: std::array::from_fn(|s| hand.discards(s).len()),
            meld_counts: std::array::from_fn(|s| hand.hand(s).melds().len()),
        }
    }
}
