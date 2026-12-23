/// CPU difficulty tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Difficulty {
    /// Discards by shanten but often carelessly, rarely calls, never folds.
    Easy,
    /// Discards by shanten, calls conservatively, folds a slow hand against a riichi.
    Medium,
    /// Also counts the tiles still to come and the dora it holds, and against a riichi folds
    /// a cheap hand and calls only into tenpai.
    Hard,
}

/// Parameters for a CPU seat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AiConfig {
    /// How well it plays.
    pub difficulty: Difficulty,
    /// Per-seat RNG seed; defaults to the match seed when unset at build time.
    pub personality_seed: Option<u64>,
}

impl AiConfig {
    /// A CPU of `difficulty`, its choices seeded from `personality_seed`.
    pub const fn new(difficulty: Difficulty, personality_seed: u64) -> Self {
        Self {
            difficulty,
            personality_seed: Some(personality_seed),
        }
    }

    /// An easy CPU seeded from `seed`.
    pub const fn easy(seed: u64) -> Self {
        Self::new(Difficulty::Easy, seed)
    }

    /// A medium CPU seeded from `seed`.
    pub const fn medium(seed: u64) -> Self {
        Self::new(Difficulty::Medium, seed)
    }

    /// A hard CPU seeded from `seed`.
    pub const fn hard(seed: u64) -> Self {
        Self::new(Difficulty::Hard, seed)
    }
}
