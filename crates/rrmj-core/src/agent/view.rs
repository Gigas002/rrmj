use crate::game::Game;
use crate::game::RoundWind;
use crate::hand::Meld;
use crate::state::{HandPhase, HandState, SEAT_COUNT};
use crate::tile::Tile;

/// A discard other seats may react to during [`HandPhase::Reaction`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingCall {
    /// The seat that discarded it.
    pub discarder: usize,
    /// The tile.
    pub tile: Tile,
}

/// What this seat's turn is focused on right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnFocus {
    /// Waiting for draw or between actions.
    Idle,
    /// A tile is callable (discard or kakan) during reaction.
    Reaction,
    /// This seat is choosing a discard / kan / riichi / tsumo.
    Discarding {
        /// The tile it drew, if it drew one (not after a call).
        drawn: Option<Tile>,
    },
}

/// Table turn state visible to one seat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TurnContext {
    /// Tile to highlight in a river, or to call during [`TurnFocus::Reaction`].
    pub latest_discard: Option<PendingCall>,
    /// What the seat is doing.
    pub focus: TurnFocus,
}

impl TurnContext {
    /// Nothing to do or highlight.
    pub const fn idle() -> Self {
        Self {
            latest_discard: None,
            focus: TurnFocus::Idle,
        }
    }

    /// Seats may react to `call`.
    pub fn reaction(call: PendingCall) -> Self {
        Self {
            latest_discard: Some(call),
            focus: TurnFocus::Reaction,
        }
    }

    /// The seat is choosing what to do with its hand, having drawn `drawn`.
    pub fn discarding(drawn: Option<Tile>) -> Self {
        Self {
            latest_discard: None,
            focus: TurnFocus::Discarding { drawn },
        }
    }

    /// Callable tile during an active reaction window.
    pub fn pending_call(&self) -> Option<PendingCall> {
        matches!(self.focus, TurnFocus::Reaction)
            .then(|| self.latest_discard)
            .flatten()
    }

    /// Tile just drawn on this seat's discard turn (hidden from other seats).
    pub fn drawn_tile(&self) -> Option<Tile> {
        match self.focus {
            TurnFocus::Discarding { drawn } => drawn,
            _ => None,
        }
    }
}

/// Public information about one seat as visible from the table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeatView {
    /// Its melds.
    pub melds: Vec<Meld>,
    /// Its discards still in its river, in order.
    pub discards: Vec<Tile>,
    /// Its discards that another seat called: they stay its own for furiten.
    pub called_discards: Vec<Tile>,
    /// Whether it declared riichi.
    pub riichi: bool,
    /// How many concealed tiles it holds.
    pub concealed_count: usize,
}

/// Information available to one seat (concealed tiles only for self).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerView {
    /// The seat this view is for.
    pub seat: usize,
    /// The dealer's seat.
    pub dealer: usize,
    /// The hand's phase.
    pub phase: HandPhase,
    /// The seat whose turn it is.
    pub current_actor: usize,
    /// The round wind.
    pub round_wind: RoundWind,
    /// The hand within the round, from 1.
    pub kyoku: u8,
    /// Honba sticks.
    pub honba: u8,
    /// Each seat's score.
    pub scores: [i32; 4],
    /// This seat's concealed tiles.
    pub own_concealed: Vec<Tile>,
    /// What every seat shows the table.
    pub seats: [SeatView; SEAT_COUNT],
    /// The dora indicators revealed.
    pub dora_indicators: Vec<Tile>,
    /// Riichi sticks on the table.
    pub table_riichi_sticks: u8,
    /// Whose turn it is, and what to react to.
    pub turn: TurnContext,
}

impl PlayerView {
    /// What `seat` sees of `game`.
    pub fn from_game(game: &Game, seat: usize) -> Self {
        Self::from_hand(
            game.hand(),
            seat,
            game.dealer(),
            game.round_wind(),
            game.kyoku(),
            game.honba(),
            *game.scores(),
        )
    }

    /// What `seat` sees of `hand`, with the match's round, honba and scores.
    pub fn from_hand(
        hand: &HandState,
        seat: usize,
        dealer: usize,
        round_wind: RoundWind,
        kyoku: u8,
        honba: u8,
        scores: [i32; 4],
    ) -> Self {
        let mut seats = std::array::from_fn(|_| SeatView {
            melds: Vec::new(),
            discards: Vec::new(),
            called_discards: Vec::new(),
            riichi: false,
            concealed_count: 0,
        });

        for (s, seat_view) in seats.iter_mut().enumerate() {
            *seat_view = SeatView {
                melds: hand.hand(s).melds().to_vec(),
                discards: hand.discards(s).to_vec(),
                called_discards: hand.called_discards(s).to_vec(),
                riichi: hand.is_riichi(s),
                concealed_count: hand.hand(s).concealed().len(),
            };
        }

        Self {
            seat,
            dealer,
            phase: hand.phase(),
            current_actor: hand.current_actor(),
            round_wind,
            kyoku,
            honba,
            scores,
            own_concealed: hand.hand(seat).concealed().tiles().to_vec(),
            seats,
            dora_indicators: hand.wall().dora_indicators(),
            table_riichi_sticks: hand.table_riichi_sticks(),
            turn: turn_context_from_hand(hand, seat),
        }
    }
}

fn turn_context_from_hand(hand: &HandState, seat: usize) -> TurnContext {
    let latest_discard = if hand.phase() == HandPhase::Reaction {
        hand.pending_call()
    } else {
        hand.last_discard()
    };

    let focus = match hand.phase() {
        HandPhase::Reaction => TurnFocus::Reaction,
        HandPhase::Discard if seat == hand.current_actor() => TurnFocus::Discarding {
            drawn: hand.last_drawn_tile(),
        },
        _ => TurnFocus::Idle,
    };

    TurnContext {
        latest_discard,
        focus,
    }
}
