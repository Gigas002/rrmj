//! A match's pacing: the CPU's delay and the two decision timers, their presets and
//! defaults. `0` means instant (CPU) or off (timers).

use rrmj_core::ai::Difficulty;

#[cfg(test)]
mod tests;

/// Pauses between CPU decisions (ms).
pub const CPU_PRESETS_MS: &[u64] = &[0, 150, 300, 500, 1000, 2000];
/// Time to choose a discard (ms); the draw is automatic.
pub const TURN_PRESETS_MS: &[u64] = &[0, 5_000, 10_000, 15_000, 30_000, 60_000];
/// Time to answer a discard: chi, pon, ron or pass (ms).
pub const RESPONSE_PRESETS_MS: &[u64] = &[0, 1_000, 3_000, 5_000, 10_000, 15_000];

/// The CPU delay when none is given or it isn't a preset.
pub const DEFAULT_CPU_MS: u64 = 300;
/// The turn timer when none is given or it isn't a preset.
pub const DEFAULT_TURN_MS: u64 = 30_000;
/// The response timer when none is given or it isn't a preset.
pub const DEFAULT_RESPONSE_MS: u64 = 5_000;

/// A match's pacing, every value one of its presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timers {
    /// Pause between CPU decisions.
    pub cpu_step_delay_ms: u64,
    /// Time to choose a discard; `0` is off.
    pub turn_timer_ms: u64,
    /// Time to answer a discard; `0` is off.
    pub response_timer_ms: u64,
}

impl Default for Timers {
    fn default() -> Self {
        Self {
            cpu_step_delay_ms: DEFAULT_CPU_MS,
            turn_timer_ms: DEFAULT_TURN_MS,
            response_timer_ms: DEFAULT_RESPONSE_MS,
        }
    }
}

impl Timers {
    /// These values, each snapped to its default when it isn't a preset.
    pub fn new(cpu_step_delay_ms: u64, turn_timer_ms: u64, response_timer_ms: u64) -> Self {
        Self {
            cpu_step_delay_ms: normalize_cpu(cpu_step_delay_ms),
            turn_timer_ms: normalize_turn(turn_timer_ms),
            response_timer_ms: normalize_response(response_timer_ms),
        }
    }

    /// The next CPU delay preset, wrapping.
    pub fn cycle_cpu(&mut self) {
        self.cpu_step_delay_ms = cycle_cpu(self.cpu_step_delay_ms);
    }

    /// The next turn timer preset, wrapping.
    pub fn cycle_turn(&mut self) {
        self.turn_timer_ms = cycle_turn(self.turn_timer_ms);
    }

    /// The next response timer preset, wrapping.
    pub fn cycle_response(&mut self) {
        self.response_timer_ms = cycle_response(self.response_timer_ms);
    }
}

/// `ms` if it is a CPU delay preset, else the default.
pub fn normalize_cpu(ms: u64) -> u64 {
    normalize_in(ms, CPU_PRESETS_MS, DEFAULT_CPU_MS)
}

/// `ms` if it is a turn timer preset, else the default.
pub fn normalize_turn(ms: u64) -> u64 {
    normalize_in(ms, TURN_PRESETS_MS, DEFAULT_TURN_MS)
}

/// `ms` if it is a response timer preset, else the default.
pub fn normalize_response(ms: u64) -> u64 {
    normalize_in(ms, RESPONSE_PRESETS_MS, DEFAULT_RESPONSE_MS)
}

fn normalize_in(ms: u64, presets: &[u64], default: u64) -> u64 {
    if presets.contains(&ms) { ms } else { default }
}

/// The CPU delay preset after `ms`, wrapping; the first one after an unknown value.
pub fn cycle_cpu(ms: u64) -> u64 {
    cycle_in(ms, CPU_PRESETS_MS)
}

/// The turn timer preset after `ms`, wrapping.
pub fn cycle_turn(ms: u64) -> u64 {
    cycle_in(ms, TURN_PRESETS_MS)
}

/// The response timer preset after `ms`, wrapping.
pub fn cycle_response(ms: u64) -> u64 {
    cycle_in(ms, RESPONSE_PRESETS_MS)
}

fn cycle_in(ms: u64, presets: &[u64]) -> u64 {
    let idx = presets.iter().position(|&v| v == ms).unwrap_or(0);
    presets[(idx + 1) % presets.len()]
}

/// The next CPU strength: easy, medium, hard, easy.
pub const fn cycle_difficulty(difficulty: Difficulty) -> Difficulty {
    match difficulty {
        Difficulty::Easy => Difficulty::Medium,
        Difficulty::Medium => Difficulty::Hard,
        Difficulty::Hard => Difficulty::Easy,
    }
}
