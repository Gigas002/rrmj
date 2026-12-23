//! The ways a hand could win ([`Recommendation`]), in words.

use rrmj_core::rules::{PathDecomposition, PathGroup, Recommendation};
use rrmj_i18n::t;

use super::{SeatNames, win_type, yaku_name};

#[cfg(test)]
mod tests;

/// How far the way is and how it wins: `Tenpai (3 waits) — Ron from West`.
pub fn way_heading(way: &Recommendation, names: SeatNames) -> String {
    let distance = match way.shanten {
        ..0 => t!("way-complete").to_owned(),
        0 => t!("way-tenpai", waits = way.wait_count),
        n => t!("way-shanten", count = i32::from(n)),
    };
    let how = win_type(way.win_type, names);
    t!("way-heading", distance = distance, how = how)
}

/// Its yaku, han, fu and points on one line, and the dora among the han on another if there
/// are any.
pub fn way_worth(way: &Recommendation) -> Vec<String> {
    let yaku: Vec<&str> = way.yaku.iter().map(|&yaku| yaku_name(yaku)).collect();
    let mut lines = vec![t!(
        "way-worth",
        yaku = yaku.join(", "),
        han = way.han,
        fu = way.fu,
        points = way.expected_points
    )];
    let mut dora = Vec::new();
    if way.dora > 0 {
        dora.push(t!("way-dora", count = way.dora));
    }
    if way.aka_dora > 0 {
        dora.push(t!("way-aka-dora", count = way.aka_dora));
    }
    if !dora.is_empty() {
        lines.push(dora.join(", "));
    }
    lines
}

/// The hand's shape: the tile to discard for it, its groups, the tiles it needs.
pub fn way_shape(shape: &PathDecomposition) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(discard) = shape.suggested_discard {
        lines.push(t!("way-discard", tile = discard.to_string()));
    }
    if !shape.groups.is_empty() {
        let groups: Vec<String> = shape.groups.iter().map(group).collect();
        lines.push(groups.join(" "));
    }
    if !shape.missing.is_empty() {
        let tiles: Vec<String> = shape
            .missing
            .iter()
            .map(|tile| format!("+{tile}"))
            .collect();
        lines.push(t!("way-need", tiles = tiles.join(" ")));
    }
    lines
}

/// `2m3m4m`, a called one `[2m3m4m]`.
fn group(group: &PathGroup) -> String {
    let mut tiles = group.tiles.clone();
    tiles.sort_by(|a, b| a.cmp_sort(*b));
    let tiles: String = tiles.iter().map(ToString::to_string).collect();
    if group.open {
        format!("[{tiles}]")
    } else {
        tiles
    }
}
