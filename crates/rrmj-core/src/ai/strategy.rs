use rand::Rng;
use rand::seq::IndexedRandom;

use crate::action::{Action, KanIntent};
use crate::agent::PlayerView;
use crate::hand::Hand;
use crate::rules::standard::dora::dora_tile;
use crate::tile::Tile;

use super::common::{
    hand_from_view, hand_without_concealed_tile, prefer_win, simulate_added_kan, simulate_call,
    simulate_closed_kan,
};
use super::defense::{any_opponent_riichi, tile_safety};
use super::shanten::{HandStrength, evaluate_hand, shanten_to_tenpai};
use super::yaku_path::has_yaku_path;

/// How eagerly the agent calls tiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallPolicy {
    /// Call only when shanten drops or ukeire strictly rises.
    Conservative,
    /// Also call when shanten is unchanged but ukeire is at least as good; against a riichi,
    /// only into tenpai.
    Aggressive,
}

#[derive(Debug, Clone, Copy)]
pub struct DiscardPolicy {
    pub call_policy: CallPolicy,
    pub min_ukeire_for_riichi: usize,
    pub min_points_for_riichi: i32,
    /// Fold against a riichi this far from tenpai or further.
    pub defend_from_shanten: i8,
    /// Also fold one from tenpai, with fewer dora than this.
    pub min_dora_to_push: u32,
    /// How much a dora kept is worth next to the tiles that improve the hand, in tenths of
    /// them; 0 ranks discards by the kinds of tiles that improve the hand.
    pub dora_weight: u32,
}

impl DiscardPolicy {
    /// Never folds.
    pub const EASY: Self = Self {
        defend_from_shanten: i8::MAX,
        ..Self::MEDIUM
    };

    pub const MEDIUM: Self = Self {
        call_policy: CallPolicy::Conservative,
        min_ukeire_for_riichi: 1,
        min_points_for_riichi: 1_000,
        defend_from_shanten: 2,
        min_dora_to_push: 0,
        dora_weight: 0,
    };

    pub const HARD: Self = Self {
        call_policy: CallPolicy::Aggressive,
        min_ukeire_for_riichi: 1,
        min_points_for_riichi: 1_000,
        defend_from_shanten: 2,
        min_dora_to_push: 2,
        dora_weight: 3,
    };
}

pub fn choose_reaction(view: &PlayerView, legal: &[Action], policy: CallPolicy) -> Action {
    if let Some(win) = prefer_win(legal) {
        return win;
    }

    let Some(hand) = hand_from_view(view) else {
        return Action::Pass;
    };
    let baseline = evaluate_hand(&hand, view);

    let Some(pending) = view.turn.pending_call() else {
        return Action::Pass;
    };

    let accept_equal_ukeire = policy == CallPolicy::Aggressive;
    let only_into_tenpai = policy == CallPolicy::Aggressive && any_opponent_riichi(view);
    let mut best = Action::Pass;
    let mut best_strength = baseline;

    for action in legal {
        if matches!(action, Action::Pass | Action::Ron) {
            continue;
        }
        let Some(after_hand) = simulate_call(&hand, *action, pending.tile) else {
            continue;
        };
        if !has_yaku_path(&after_hand, view) {
            continue;
        }
        let strength = evaluate_hand(&after_hand, view);
        if only_into_tenpai && strength.shanten > 0 {
            continue;
        }
        if strength.improves_over(baseline, accept_equal_ukeire)
            && strength.is_better_than(best_strength)
        {
            best_strength = strength;
            best = *action;
        }
    }

    if best == Action::Pass {
        Action::Pass
    } else {
        best
    }
}

fn should_defend(view: &PlayerView, hand: &Hand, policy: DiscardPolicy) -> bool {
    if !any_opponent_riichi(view) {
        return false;
    }
    let shanten = shanten_to_tenpai(hand);
    shanten >= policy.defend_from_shanten
        || (shanten == 1 && dora_count(hand, view) < policy.min_dora_to_push)
}

/// The dora `hand` holds, red fives among them.
fn dora_count(hand: &Hand, view: &PlayerView) -> u32 {
    let melds = hand.melds().iter().flat_map(|meld| meld.tiles());
    let tiles = hand.concealed().tiles().iter().chain(melds);
    let dora = tiles.map(|tile| {
        let indicated = view
            .dora_indicators
            .iter()
            .filter(|&&indicator| dora_tile(indicator).is_some_and(|d| d.matches_identity(*tile)));
        usize::from(tile.is_red()) + indicated.count()
    });
    u32::try_from(dora.sum::<usize>()).unwrap_or(u32::MAX)
}

pub fn choose_discard(
    rng: &mut impl Rng,
    view: &PlayerView,
    legal: &[Action],
    policy: DiscardPolicy,
) -> Action {
    if let Some(kan) = choose_kan(rng, view, legal, policy) {
        return kan;
    }

    let Some(hand) = hand_from_view(view) else {
        return legal[0];
    };

    let defending = should_defend(view, &hand, policy);
    let can_riichi =
        !defending && hand.is_closed() && view.scores[view.seat] >= policy.min_points_for_riichi;

    let mut candidates: Vec<Action> = legal
        .iter()
        .copied()
        .filter(|action| matches!(action, Action::Discard(_)))
        .collect();
    if can_riichi {
        candidates.extend(
            legal
                .iter()
                .copied()
                .filter(|action| matches!(action, Action::Riichi { .. })),
        );
    }

    if candidates.is_empty() {
        return *legal
            .choose(rng)
            .expect("legal discard actions expected in discard phase");
    }

    let mut ranked: Vec<(Action, HandStrength, u16)> = Vec::new();
    for action in candidates {
        if let Some((strength, safety)) = score_discard(view, &hand, action, defending, policy) {
            ranked.push((action, strength, safety));
        }
    }

    if ranked.is_empty() {
        return *legal
            .iter()
            .find(|action| matches!(action, Action::Discard(_)))
            .expect("discard fallback");
    }

    if defending {
        // Folding: the safest tile first; efficiency only breaks ties.
        ranked.sort_by(|(_, a, sa), (_, b, sb)| {
            sb.cmp(sa)
                .then(a.shanten.cmp(&b.shanten))
                .then(b.ukeire.cmp(&a.ukeire))
                .then(b.weighted.cmp(&a.weighted))
        });
        return ranked[0].0;
    }

    let best_shanten = ranked.iter().map(|(_, s, _)| s.shanten).min().unwrap();
    ranked.retain(|(_, s, _)| s.shanten == best_shanten);

    if policy.dora_weight > 0 {
        let value = |action: &Action, strength: &HandStrength| {
            let after =
                discarded(*action).and_then(|tile| hand_without_concealed_tile(&hand, tile));
            let dora = after.map_or(0, |after| dora_count(&after, view));
            strength.weighted * (10 + policy.dora_weight * dora)
        };
        let ranked = ranked
            .iter()
            .map(|(action, s, _)| (*action, value(action, s)));
        return pick_best(rng, ranked).unwrap_or(legal[0]);
    }

    let best_ukeire = ranked.iter().map(|(_, s, _)| s.ukeire).max().unwrap();
    ranked.retain(|(_, s, _)| s.ukeire == best_ukeire);

    let ranked = ranked.iter().map(|(action, s, _)| (*action, s.weighted));
    pick_best(rng, ranked).unwrap_or(legal[0])
}

/// One of the actions with the highest value, at random.
fn pick_best(rng: &mut impl Rng, ranked: impl Iterator<Item = (Action, u32)>) -> Option<Action> {
    let ranked: Vec<(Action, u32)> = ranked.collect();
    let best = ranked.iter().map(|(_, value)| *value).max()?;
    let top: Vec<Action> = ranked
        .iter()
        .filter(|(_, value)| *value == best)
        .map(|(action, _)| *action)
        .collect();
    top.choose(rng).copied()
}

/// The tile `action` discards, if it does.
fn discarded(action: Action) -> Option<Tile> {
    match action {
        Action::Discard(tile) | Action::Riichi { discard: tile } => Some(tile),
        _ => None,
    }
}

fn choose_kan(
    rng: &mut impl Rng,
    view: &PlayerView,
    legal: &[Action],
    policy: DiscardPolicy,
) -> Option<Action> {
    let hand = hand_from_view(view)?;
    let baseline = evaluate_hand(&hand, view);
    let accept_equal_ukeire = policy.call_policy == CallPolicy::Aggressive;

    let mut best: Option<(Action, HandStrength)> = None;
    for action in legal {
        let after = match action {
            Action::Kan(KanIntent::Closed { tile }) => simulate_closed_kan(&hand, *tile)?,
            Action::Kan(KanIntent::Added { meld_index }) => simulate_added_kan(&hand, *meld_index)?,
            _ => continue,
        };
        let strength = evaluate_hand(&after, view);
        if strength.improves_over(baseline, accept_equal_ukeire)
            && best
                .as_ref()
                .is_none_or(|(_, best_strength)| strength.is_better_than(*best_strength))
        {
            best = Some((*action, strength));
        }
    }

    best.map(|(action, _)| action).or_else(|| {
        // Declare closed kan when one-shanten or closer and it does not worsen shanten.
        if baseline.shanten > 1 {
            return None;
        }
        let mut neutral: Vec<Action> = Vec::new();
        for action in legal {
            let after = match action {
                Action::Kan(KanIntent::Closed { tile }) => simulate_closed_kan(&hand, *tile)?,
                Action::Kan(KanIntent::Added { meld_index }) => {
                    simulate_added_kan(&hand, *meld_index)?
                }
                _ => continue,
            };
            let strength = evaluate_hand(&after, view);
            if strength.shanten <= baseline.shanten && strength.ukeire + 1 >= baseline.ukeire {
                neutral.push(*action);
            }
        }
        neutral.choose(rng).copied()
    })
}

fn score_discard(
    view: &PlayerView,
    hand: &Hand,
    action: Action,
    defending: bool,
    policy: DiscardPolicy,
) -> Option<(HandStrength, u16)> {
    let tile = discarded(action)?;
    let after = hand_without_concealed_tile(hand, tile)?;
    let mut strength = evaluate_hand(&after, view);
    if matches!(action, Action::Riichi { .. }) {
        if strength.waits() < policy.min_ukeire_for_riichi {
            return None;
        }
        // Counted twice: a riichi beats the same discard without it.
        strength.weighted = strength.weighted.saturating_mul(2);
    }
    let safety = if defending {
        tile_safety(view, tile)
    } else {
        0
    };
    Some((strength, safety))
}
