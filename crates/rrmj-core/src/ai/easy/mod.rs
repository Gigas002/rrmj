use rand::rngs::StdRng;
use rand::seq::IndexedRandom;
use rand::{Rng, RngExt, SeedableRng};

use crate::action::Action;
use crate::agent::{Agent, PlayerView};
use crate::state::HandPhase;

use super::common::prefer_win;
use super::strategy::{CallPolicy, DiscardPolicy, choose_discard, choose_reaction};

/// Of ten discards, those made without a thought. At three it wins 7 % of hands against three
/// medium agents, at one 15 %, at four 4 %.
const CARELESS: u32 = 3;
/// Of ten calls that would help, those it sees.
const CALLS: u32 = 2;

/// Builds its hand towards tenpai but often throws any tile, rarely calls, and never folds.
#[derive(Debug)]
pub struct EasyAgent {
    rng: StdRng,
}

impl EasyAgent {
    /// An easy agent whose choices are seeded from `seed`.
    pub fn new(seed: u64) -> Self {
        Self {
            rng: StdRng::seed_from_u64(seed),
        }
    }
}

/// Any of the discards of `legal`.
fn any_discard(rng: &mut impl Rng, legal: &[Action]) -> Option<Action> {
    let discards = legal.iter().filter(|a| matches!(a, Action::Discard(_)));
    discards.copied().collect::<Vec<_>>().choose(rng).copied()
}

impl Agent for EasyAgent {
    /// A win if `legal` offers one.
    ///
    /// # Panics
    ///
    /// When `legal` is empty.
    fn decide(&mut self, view: &PlayerView, legal: &[Action]) -> Action {
        if let Some(win) = prefer_win(legal) {
            return win;
        }
        match view.phase {
            HandPhase::Reaction if !self.rng.random_ratio(CALLS, 10) => Action::Pass,
            HandPhase::Reaction => choose_reaction(view, legal, CallPolicy::Conservative),
            HandPhase::Discard => {
                if self.rng.random_ratio(CARELESS, 10)
                    && let Some(discard) = any_discard(&mut self.rng, legal)
                {
                    return discard;
                }
                choose_discard(&mut self.rng, view, legal, DiscardPolicy::EASY)
            }
            _ => *legal
                .choose(&mut self.rng)
                .expect("legal actions must be non-empty"),
        }
    }
}
