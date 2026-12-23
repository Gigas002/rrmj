use crate::game::{AbortiveDrawKind, AbortiveTrigger};
use crate::hand::Hand;
use crate::rules::RulesConfig;
use crate::rules::flow::GameFlowPolicy;
use crate::rules::recommendations::Recommendation;
use crate::scoring::{ScoringResult, WinType};
use crate::state::HandState;
use crate::tile::{Tile, TileKind};

/// Identifies a ruleset implementation (yaku table, scoring, match flow).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum RulesProfileId {
    /// The standard riichi rules (docs/RULES.md).
    Standard,
}

impl RulesProfileId {
    /// Every profile.
    pub const ALL: [Self; 1] = [Self::Standard];

    /// Its id in the config and recordings: `standard`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
        }
    }

    /// The profile an id names, case ignored.
    ///
    /// # Errors
    ///
    /// An id no profile has; the message names the ids there are.
    pub fn parse(name: &str) -> Result<Self, String> {
        match name.to_ascii_lowercase().as_str() {
            "standard" => Ok(Self::Standard),
            other => Err(format!(
                "unknown rules profile '{other}' (expected standard)"
            )),
        }
    }

    /// The next profile, wrapping: for cycling through them in a menu.
    pub fn next(self) -> Self {
        let all = Self::ALL;
        let idx = all.iter().position(|p| *p == self).unwrap_or(0);
        all[(idx + 1) % all.len()]
    }
}

/// Extra flags for win-timing yaku that are not inferable from hand tiles alone.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WinTimingFlags {
    /// Whether the win is on a tile added to a pon.
    pub is_chankan: bool,
}

/// Context for evaluating a win under a rules profile.
#[derive(Debug, Clone)]
pub struct WinContext<'a> {
    /// The hand being won.
    pub state: &'a HandState,
    /// The winning seat.
    pub winner: usize,
    /// Tsumo or ron.
    pub win_type: WinType,
    /// The winning tile.
    pub win_tile: Tile,
    /// Tsumo on the last live-wall tile (haitei raoyue).
    pub is_haitei: bool,
    /// Ron on the last discard with an empty live wall (houtei raoyui).
    pub is_houtei: bool,
    /// Tsumo on a rinshan replacement tile after kan.
    pub is_rinshan: bool,
    /// Ron on a tile added during kakan.
    pub is_chankan: bool,
    /// Takes honba and table riichi sticks (see [`WinContext::with_bonus`]).
    pub collects_bonus: bool,
    /// Counts the ura dora (see [`WinContext::without_ura`]).
    pub counts_ura: bool,
}

impl<'a> WinContext<'a> {
    /// The context of `winner`'s win on `win_tile` in `state`; it takes the honba and sticks.
    pub fn new(
        state: &'a HandState,
        winner: usize,
        win_type: WinType,
        win_tile: Tile,
        timing: WinTimingFlags,
    ) -> Self {
        Self {
            state,
            winner,
            win_type,
            win_tile,
            is_haitei: state.is_haitei_win(win_type),
            is_houtei: state.is_houtei_win(win_type),
            is_rinshan: state.is_rinshan_win(win_type),
            is_chankan: timing.is_chankan,
            collects_bonus: true,
            counts_ura: true,
        }
    }

    /// For a hand not won yet: its ura dora are still face down, so they don't count.
    #[must_use]
    pub fn without_ura(mut self) -> Self {
        self.counts_ura = false;
        self
    }

    /// Whether this winner also takes the honba and the riichi sticks on the
    /// table. Only the first winner of a multiple ron does.
    pub fn with_bonus(mut self, collects_bonus: bool) -> Self {
        self.collects_bonus = collects_bonus;
        self
    }

    /// The winner's hand.
    pub fn hand(&self) -> &Hand {
        self.state.hand(self.winner)
    }

    /// Closed hand: no chi, pon or open kan (closed kans are allowed).
    pub fn is_menzen(&self) -> bool {
        self.hand().is_closed()
    }

    /// Whether the winner declared riichi.
    pub fn is_riichi(&self) -> bool {
        self.state.is_riichi(self.winner)
    }

    /// Whether this is tenhou: the dealer's win on the deal.
    pub fn is_tenhou(&self) -> bool {
        self.state.is_tenhou_win(self.winner, self.win_type)
    }

    /// Whether this is chiihou: another seat's tsumo on its first draw.
    pub fn is_chiihou(&self) -> bool {
        self.state.is_chiihou_win(self.winner, self.win_type)
    }

    /// Whether this is renhou: a ron before the winner's first draw.
    pub fn is_renhou(&self) -> bool {
        self.state.is_renhou_win(self.winner, self.win_type)
    }
}

/// Ruleset implementation boundary (yaku, scoring, draw policies).
pub trait RulesProfile: Send + Sync {
    /// Its id.
    fn id(&self) -> RulesProfileId;

    /// Whether the win in `ctx` holds: a complete hand with at least one yaku (furiten is
    /// the hand state's to check).
    fn can_win(&self, ctx: &WinContext<'_>, config: &RulesConfig) -> bool;

    /// Whether `hand` is one tile from complete.
    fn is_tenpai(&self, hand: &Hand, config: &RulesConfig) -> bool;

    /// The kinds that complete `hand`, with a yaku or without (what furiten looks at).
    fn waits(&self, hand: &Hand, config: &RulesConfig) -> Vec<TileKind>;

    /// Whether discarding this tile keeps the hand tenpai (required for riichi declaration).
    fn is_riichi_discard(&self, hand: &Hand, discard: Tile, config: &RulesConfig) -> bool;

    /// Whether a seat in riichi may declare a closed kan of `kan_tile` after drawing `drawn`.
    fn riichi_kan_allowed(
        &self,
        hand: &Hand,
        drawn: Tile,
        kan_tile: Tile,
        config: &RulesConfig,
    ) -> bool;

    /// Scores the win in `ctx`: yaku, han, fu and payments.
    fn score_win(&self, ctx: &WinContext<'_>, config: &RulesConfig) -> ScoringResult;

    /// Scored win paths for planning UI (sorted by expected points, then shanten).
    fn recommendations(
        &self,
        state: &HandState,
        seat: usize,
        config: &RulesConfig,
        limit: usize,
    ) -> Vec<Recommendation>;

    /// Each seat's score change at an exhaustive draw (tenpai payments), by seat.
    fn score_exhaustive_draw(&self, state: &HandState, config: &RulesConfig) -> [i32; 4];

    /// The abortive draw `trigger` causes in `state`, if any.
    fn detect_abortive(
        &self,
        state: &HandState,
        config: &RulesConfig,
        trigger: AbortiveTrigger,
    ) -> Option<AbortiveDrawKind>;

    /// How the match moves on after a hand: dealer rotation, honba, the end.
    fn game_flow(&self) -> &dyn GameFlowPolicy;
}
