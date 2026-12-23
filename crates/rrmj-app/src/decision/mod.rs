//! A seat's decision: its legal actions grouped for a menu, the action taken for it when it
//! has no real choice or its time runs out, and the timer it sees.

use rrmj_core::action::{Action, KanIntent};
use rrmj_core::state::HandPhase;
use rrmj_core::tile::Tile;

#[cfg(test)]
mod tests;

/// Which decision timer runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerKind {
    /// Choosing a discard.
    Turn,
    /// Answering a discard.
    Response,
}

/// A running decision timer, as a frontend shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeatTimer {
    /// Which timer.
    pub kind: TimerKind,
    /// Time left.
    pub remaining_ms: u64,
    /// The whole limit.
    pub total_ms: u64,
}

/// A seat's legal actions, grouped for a menu.
#[derive(Debug, Clone, Default)]
pub struct ActionMenu {
    /// Tiles it may discard, sorted.
    pub discards: Vec<Tile>,
    /// Discards that declare riichi, sorted.
    pub riichi: Vec<Tile>,
    /// Tiles it may declare a closed kan of, sorted.
    pub closed_kans: Vec<Tile>,
    /// Melds it may add a fourth tile to (added kan), by index.
    pub kakan: Vec<usize>,
    /// The chi it may call.
    pub chi: Vec<[Tile; 3]>,
    /// Whether it may ron.
    pub can_ron: bool,
    /// Whether it may pon.
    pub can_pon: bool,
    /// Whether it may call an open kan.
    pub can_open_kan: bool,
    /// Whether it may pass.
    pub can_pass: bool,
    /// Whether it may tsumo.
    pub can_tsumo: bool,
    /// Whether it may abort the hand on nine terminals.
    pub can_abort_nine_terminals: bool,
}

impl ActionMenu {
    /// The menu for these legal actions.
    pub fn from_legal(legal: &[Action]) -> Self {
        let mut menu = Self::default();
        for &action in legal {
            match action {
                Action::Discard(tile) => menu.discards.push(tile),
                Action::Riichi { discard } => menu.riichi.push(discard),
                Action::Kan(KanIntent::Closed { tile }) => menu.closed_kans.push(tile),
                Action::Kan(KanIntent::Added { meld_index }) => menu.kakan.push(meld_index),
                Action::Chi { tiles } => menu.chi.push(tiles),
                Action::Ron => menu.can_ron = true,
                Action::Pon => menu.can_pon = true,
                Action::Kan(KanIntent::Open) => menu.can_open_kan = true,
                Action::Pass => menu.can_pass = true,
                Action::Tsumo => menu.can_tsumo = true,
                Action::AbortiveNineTerminals => menu.can_abort_nine_terminals = true,
                Action::Draw => {}
            }
        }
        menu.discards.sort();
        menu.riichi.sort();
        menu.closed_kans.sort();
        menu.kakan.sort_unstable();
        menu.kakan.dedup();
        menu
    }

    /// Whether this is an answer to a discard.
    pub fn is_reaction(&self) -> bool {
        self.can_ron || self.can_pon || self.can_open_kan || self.can_pass || !self.chi.is_empty()
    }

    /// Reaction window where the only legal choice is to pass.
    pub fn is_pass_only(&self) -> bool {
        self.can_pass && !self.can_ron && !self.can_pon && !self.can_open_kan && self.chi.is_empty()
    }
}

/// The action to take without asking when the seat has no real choice:
/// the draw, a reaction where only pass is legal, or a discard turn where
/// one tile is the only legal discard (riichi tsumogiri).
pub fn forced_action(legal: &[Action], phase: HandPhase, menu: &ActionMenu) -> Option<Action> {
    match phase {
        HandPhase::Draw => legal.contains(&Action::Draw).then_some(Action::Draw),
        HandPhase::Reaction if menu.is_pass_only() => Some(Action::Pass),
        HandPhase::Discard => match legal.first() {
            Some(&only @ Action::Discard(_)) if legal.iter().all(|action| *action == only) => {
                Some(only)
            }
            _ => None,
        },
        _ => None,
    }
}

/// What a seat does when its decision timer runs out: never throw away a
/// win (tsumo or ron when offered), otherwise discard the drawn tile
/// (tsumogiri) or pass. With no drawn tile (dealer's first turn, after a
/// call) the rightmost tile of the sorted hand goes.
pub fn timeout_action(
    legal: &[Action],
    phase: HandPhase,
    menu: &ActionMenu,
    drawn: Option<Tile>,
) -> Option<Action> {
    match phase {
        HandPhase::Reaction if menu.can_ron => Some(Action::Ron),
        HandPhase::Reaction => Some(Action::Pass),
        HandPhase::Draw => Some(Action::Draw),
        HandPhase::Discard if menu.can_tsumo => Some(Action::Tsumo),
        HandPhase::Discard => drawn
            .map(Action::Discard)
            .filter(|action| legal.contains(action))
            .or_else(|| menu.discards.last().copied().map(Action::Discard)),
        HandPhase::Ended => None,
    }
    .filter(|action| legal.contains(action))
}
