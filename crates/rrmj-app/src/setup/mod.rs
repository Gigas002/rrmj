//! A new match's seats and pacing, before it starts: exactly one human seat, a CPU
//! strength per CPU seat.

use rrmj_core::agent::PlayerSlot;
use rrmj_core::ai::{AiConfig, Difficulty, GameSetup};

use crate::prefs::{self, Timers};

#[cfg(test)]
mod tests;

/// The seats and pacing of a match about to start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchSetup {
    /// Who plays each seat; exactly one is human.
    pub slots: [PlayerSlot; 4],
    /// Each seat's strength when it is a CPU.
    pub difficulties: [Difficulty; 4],
    /// The human's seat.
    pub human_seat: usize,
    /// The match's pacing.
    pub timers: Timers,
    /// The strength behind any seat without its own.
    pub default_difficulty: Difficulty,
}

impl MatchSetup {
    /// The human in `human_seat` (taken modulo 4), three CPUs of `default_difficulty`.
    pub fn new(default_difficulty: Difficulty, human_seat: usize, timers: Timers) -> Self {
        let human_seat = human_seat % 4;
        let mut slots = [PlayerSlot::Cpu; 4];
        slots[human_seat] = PlayerSlot::Human;
        Self {
            slots,
            difficulties: [default_difficulty; 4],
            human_seat,
            timers,
            default_difficulty,
        }
    }

    /// Meant to switch `seat` between human and CPU while one seat stays human; as written
    /// every switch is undone (docs/AUDIT.md, finding on the seat toggle).
    pub fn toggle_slot(&mut self, seat: usize) {
        self.slots[seat] = match self.slots[seat] {
            PlayerSlot::Human => PlayerSlot::Cpu,
            PlayerSlot::Cpu | PlayerSlot::Remote => PlayerSlot::Human,
        };
        if self.slots[self.human_seat] != PlayerSlot::Human {
            if let Some(seat) = self.slots.iter().position(|&s| s == PlayerSlot::Human) {
                self.human_seat = seat;
            } else {
                self.slots[self.human_seat] = PlayerSlot::Human;
            }
        }
        for seat in 0..4 {
            if seat != self.human_seat && self.slots[seat] == PlayerSlot::Human {
                self.slots[seat] = PlayerSlot::Cpu;
            }
        }
    }

    /// The next strength for `seat`, when it is a CPU.
    pub fn cycle_difficulty(&mut self, seat: usize) {
        if self.slots[seat] == PlayerSlot::Cpu {
            self.difficulties[seat] = prefs::cycle_difficulty(self.difficulties[seat]);
        }
    }

    /// Moves the human to the next seat; every other seat becomes a CPU.
    pub fn next_human_seat(&mut self) {
        self.human_seat = (self.human_seat + 1) % 4;
        for seat in 0..4 {
            self.slots[seat] = if seat == self.human_seat {
                PlayerSlot::Human
            } else {
                PlayerSlot::Cpu
            };
        }
    }

    /// The engine's setup: each CPU's agent seeded from `seed` and its seat.
    pub fn to_game_setup(&self, seed: u64) -> GameSetup {
        let seat_ai = std::array::from_fn(|seat| {
            (self.slots[seat] == PlayerSlot::Cpu)
                .then(|| ai_config(self.difficulties[seat], seed.wrapping_add(seat as u64)))
        });
        GameSetup {
            slots: self.slots,
            default_ai: ai_config(self.default_difficulty, seed),
            seat_ai,
        }
    }
}

fn ai_config(difficulty: Difficulty, seed: u64) -> AiConfig {
    match difficulty {
        Difficulty::Easy => AiConfig::easy(seed),
        Difficulty::Medium => AiConfig::medium(seed),
        Difficulty::Hard => AiConfig::hard(seed),
    }
}
