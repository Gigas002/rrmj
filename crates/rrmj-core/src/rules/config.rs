use super::RulesProfileId;
use crate::game::GameLength;

#[cfg(feature = "serde")]
fn default_double_ron() -> bool {
    true
}

/// Tunable parameters within a [`RulesProfileId`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RulesConfig {
    /// The rules profile.
    pub profile: RulesProfileId,
    /// Each seat's score at the start.
    pub starting_points: i32,
    /// Whether one five of each suit is red (aka dora).
    pub aka_dora: bool,
    /// Whether 4 han 30 fu and 3 han 60 fu round up to mangan (kiriage mangan).
    pub kiriage: bool,
    #[cfg_attr(
        feature = "serde",
        serde(rename = "game_length", alias = "match_length")
    )]
    /// East only, or East and South (hanchan).
    pub game_length: GameLength,
    /// When set, the match ends as soon as any seat reaches this score.
    pub target_score: Option<i32>,
    /// Whether a seat may abort with nine terminals and honors (kyuushu kyuuhai).
    pub abortive_nine_terminals: bool,
    /// Whether four same winds on the first turns abort the hand.
    pub abortive_four_winds: bool,
    /// Whether four kans by more than one seat abort the hand.
    pub abortive_four_kongs: bool,
    /// Whether four riichi declarations abort the hand.
    pub abortive_four_riichis: bool,
    /// Two players may win on the same discard.
    #[cfg_attr(feature = "serde", serde(default = "default_double_ron"))]
    pub double_ron: bool,
    /// Three players may win on the same discard (requires `double_ron`).
    #[cfg_attr(feature = "serde", serde(default))]
    pub triple_ron: bool,
}

impl RulesConfig {
    /// Default parameters for standard Japanese riichi.
    pub fn standard() -> Self {
        Self::default_for(RulesProfileId::Standard)
    }

    /// The default options of `profile`.
    pub fn default_for(profile: RulesProfileId) -> Self {
        match profile {
            RulesProfileId::Standard => Self {
                profile,
                starting_points: 25_000,
                aka_dora: true,
                kiriage: false,
                game_length: GameLength::Hanchan,
                target_score: None,
                abortive_nine_terminals: true,
                abortive_four_winds: true,
                abortive_four_kongs: true,
                abortive_four_riichis: true,
                double_ron: true,
                triple_ron: false,
            },
        }
    }

    /// How many seats may win on one discard: 1, 2 with double ron, 3 with triple ron.
    pub fn max_rons(&self) -> usize {
        if self.triple_ron {
            3
        } else if self.double_ron {
            2
        } else {
            1
        }
    }
}
