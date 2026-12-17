use crate::action::{Action, KanIntent};
use crate::state::calls::{CallKind, call_priority, seat_priority};

/// What seats are reacting to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ReactionKind {
    /// A discard: seats may chi, pon, kan or ron it.
    #[default]
    Discard,
    /// A tile added to a pon: seats may only ron it (chankan).
    Kakan,
}

/// The responses to a discard or an added tile, seat by seat, until every seat has one.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ReactionState {
    /// The seat that discarded or added the tile.
    pub discarder: usize,
    /// The tile.
    pub tile: crate::tile::Tile,
    /// A discard or an added tile.
    #[cfg_attr(feature = "serde", serde(default))]
    pub kind: ReactionKind,
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    /// For an added tile, the pon it was added to, as an index into the seat's melds.
    pub kakan_meld_index: Option<usize>,
    responses: [Option<Action>; 4],
}

impl ReactionState {
    /// The reaction to `discarder`'s discard of `tile`.
    pub fn new(discarder: usize, tile: crate::tile::Tile) -> Self {
        Self::new_discard(discarder, tile)
    }

    /// The reaction to `discarder`'s discard of `tile`.
    pub fn new_discard(discarder: usize, tile: crate::tile::Tile) -> Self {
        Self {
            discarder,
            tile,
            kind: ReactionKind::Discard,
            kakan_meld_index: None,
            responses: [None, None, None, None],
        }
    }

    /// The reaction to `seat` adding `tile` to its pon at `meld_index`.
    pub fn new_kakan(seat: usize, tile: crate::tile::Tile, meld_index: usize) -> Self {
        Self {
            discarder: seat,
            tile,
            kind: ReactionKind::Kakan,
            kakan_meld_index: Some(meld_index),
            responses: [None, None, None, None],
        }
    }

    /// Whether `seat` may still respond: not the discarder, and not yet responded.
    pub fn can_respond(&self, seat: usize) -> bool {
        seat != self.discarder && self.responses[seat].is_none()
    }

    /// Records `seat`'s response.
    pub fn record(&mut self, seat: usize, action: Action) {
        self.responses[seat] = Some(action);
    }

    /// Whether every seat but the discarder has responded.
    pub fn is_complete(&self) -> bool {
        (0..4).all(|seat| seat == self.discarder || self.responses[seat].is_some())
    }

    /// The seats that declared ron, nearest the discarder's right first, at most `max_rons`.
    pub fn ron_winners(&self, max_rons: usize) -> Vec<usize> {
        let mut seats: Vec<usize> = (0..4)
            .filter(|&seat| {
                seat != self.discarder && matches!(self.responses[seat], Some(Action::Ron))
            })
            .collect();
        seats.sort_by_key(|&seat| seat_priority(self.discarder, seat));
        seats.truncate(max_rons);
        seats
    }

    /// Once every seat has responded and none won: the call that goes ahead (a kan or pon
    /// before a chi, the nearer seat on a tie) and its seat.
    pub fn winning_call(&self) -> Option<(usize, Action)> {
        if !self.is_complete() {
            return None;
        }

        if !self.ron_winners(usize::MAX).is_empty() {
            return None;
        }

        let mut best: Option<(usize, Action, u8, u8)> = None;
        for seat in 0..4 {
            if seat == self.discarder {
                continue;
            }
            let Some(action) = self.responses[seat] else {
                continue;
            };
            let Some(priority) = reaction_priority(action) else {
                continue;
            };

            let distance = seat_priority(self.discarder, seat);
            if best.is_none_or(|(_, _, p, d)| priority > p || (priority == p && distance < d)) {
                best = Some((seat, action, priority, distance));
            }
        }

        best.map(|(seat, action, _, _)| (seat, action))
    }
}

pub fn reaction_priority(action: Action) -> Option<u8> {
    match action {
        Action::Ron => Some(3),
        Action::Kan(KanIntent::Open) => Some(call_priority(CallKind::OpenKan)),
        Action::Pon => Some(call_priority(CallKind::Pon)),
        Action::Chi { .. } => Some(call_priority(CallKind::Chi)),
        _ => None,
    }
}

pub fn call_kind(action: Action) -> Option<CallKind> {
    match action {
        Action::Chi { .. } => Some(CallKind::Chi),
        Action::Pon => Some(CallKind::Pon),
        Action::Kan(KanIntent::Open) => Some(CallKind::OpenKan),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
