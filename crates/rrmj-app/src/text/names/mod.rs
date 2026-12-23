//! What the seats of a match are called: the wind each has in the hand being played, and
//! where it sits from the seat shown, `South (You)`, `West (Right)`. The winds move with
//! the dealer; the places stay.

use rrmj_core::event::Event;

use super::seat_name;

#[cfg(test)]
mod tests;

/// The seats' names in one hand, seen from one seat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeatNames {
    dealer: usize,
    shown: usize,
}

impl SeatNames {
    /// The names while `dealer` deals, seen from `shown`.
    pub fn new(dealer: usize, shown: usize) -> Self {
        Self {
            dealer: dealer % 4,
            shown: shown % 4,
        }
    }

    /// The seat's wind in this hand: `South`.
    pub fn wind(&self, seat: usize) -> &'static str {
        seat_name((seat % 4 + 4 - self.dealer) % 4)
    }

    /// The seat's wind and place: `South (You)`.
    pub fn name(&self, seat: usize) -> String {
        let place = match (seat % 4 + 4 - self.shown) % 4 {
            0 => "You",
            1 => "Right",
            2 => "Across",
            _ => "Left",
        };
        format!("{} ({place})", self.wind(seat))
    }

    /// The names once `event` happened: a new hand's dealer changes them.
    pub fn after(self, event: &Event) -> Self {
        match event {
            Event::Dealt { dealer } | Event::HandStarted { dealer, .. } => {
                Self::new(*dealer, self.shown)
            }
            _ => self,
        }
    }

    /// `South (You) +1500, West (Right) -1500`: the seats whose score changed; `no change`
    /// when none did.
    pub fn deltas(&self, deltas: &[i32; 4]) -> String {
        let changed = deltas.iter().enumerate().filter(|(_, delta)| **delta != 0);
        let parts: Vec<String> = changed
            .map(|(seat, delta)| format!("{} {delta:+}", self.name(seat)))
            .collect();
        if parts.is_empty() {
            "no change".into()
        } else {
            parts.join(", ")
        }
    }

    /// `1. South (You) 31000`: the seats by score, equal ones by who dealt first.
    pub fn standings(&self, scores: &[i32; 4]) -> Vec<Standing> {
        let mut seats = [0, 1, 2, 3];
        seats.sort_by_key(|&seat| (std::cmp::Reverse(scores[seat]), seat));
        let ranked = seats.into_iter().zip(1..);
        ranked
            .map(|(seat, place)| Standing {
                place,
                seat,
                name: self.name(seat),
                score: scores[seat],
            })
            .collect()
    }
}

/// A seat's place in the standings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Standing {
    /// Its place, from 1.
    pub place: usize,
    /// The seat.
    pub seat: usize,
    /// Its name: `South (You)`.
    pub name: String,
    /// Its score.
    pub score: i32,
}
