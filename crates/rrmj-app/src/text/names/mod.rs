//! What the seats of a match are called: the wind each has in the hand being played, and
//! where it sits from the seat shown, `South (You)`, `West (Right)`. The winds move with
//! the dealer; the places stay.

use rrmj_core::event::Event;
use rrmj_i18n::t;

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
            0 => t!("place-you"),
            1 => t!("place-right"),
            2 => t!("place-across"),
            _ => t!("place-left"),
        };
        t!("seat-name", wind = self.wind(seat), place = place)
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
            .map(|(seat, delta)| {
                let points = format!("{delta:+}");
                t!("seat-points", seat = self.name(seat), points = points)
            })
            .collect();
        if parts.is_empty() {
            t!("points-unchanged").into()
        } else {
            parts.join(", ")
        }
    }

    /// `South (You) 31000, West (Right) 25000`: the seats and their scores, by score.
    pub fn scores(&self, scores: &[i32; 4]) -> String {
        let standings = self.standings(scores).into_iter();
        let parts = standings
            .map(|standing| t!("seat-points", seat = standing.name, points = standing.score));
        parts.collect::<Vec<_>>().join(", ")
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
