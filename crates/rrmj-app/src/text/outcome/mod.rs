//! What a hand's end says: the winner, yaku and payments, or the draw, between hands.

use rrmj_core::event::Event;
use rrmj_core::scoring::{ScoringResult, WinType};
use rrmj_core::state::HandEndReason;
use rrmj_i18n::t;

use super::{SeatNames, abortive_label};

#[cfg(test)]
mod tests;

/// Summary shown between hands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandResultSummary {
    /// Its heading: `Hand won`, `Exhaustive draw` ...
    pub title: String,
    /// Its body, line by line; empty lines separate sections.
    pub lines: Vec<String>,
}

/// The summary of the hand whose events these are; `None` while it hasn't ended. `names`
/// are the seats' names in that hand.
pub fn summary_from_events(events: &[Event], names: SeatNames) -> Option<HandResultSummary> {
    let wins: Vec<(usize, &ScoringResult)> = events
        .iter()
        .filter_map(|event| match event {
            Event::Won { seat, scoring } => Some((*seat, scoring)),
            _ => None,
        })
        .collect();
    let adjusted = events.iter().find_map(|event| match event {
        Event::ScoresAdjusted { deltas } => Some(*deltas),
        _ => None,
    });
    match wins.as_slice() {
        [] => {}
        [(seat, scoring)] => return Some(win_summary(*seat, scoring, adjusted, names)),
        _ => return Some(multi_win_summary(&wins, adjusted, names)),
    }

    if let Some((deltas, tenpai)) = events.iter().find_map(|event| match event {
        Event::ExhaustiveDraw { deltas, tenpai } => Some((*deltas, *tenpai)),
        _ => None,
    }) {
        let seats = |want: bool| {
            let seats: Vec<String> = (0..4)
                .filter(|&seat| tenpai[seat] == want)
                .map(|seat| names.name(seat))
                .collect();
            if seats.is_empty() {
                t!("result-no-seats").into()
            } else {
                seats.join(", ")
            }
        };
        let mut lines = vec![
            t!("result-no-winner").into(),
            t!("result-tenpai", seats = seats(true)),
            t!("result-noten", seats = seats(false)),
            String::new(),
            t!("result-changes").into(),
        ];
        lines.extend(delta_lines(&deltas, names));
        return Some(HandResultSummary {
            title: t!("result-exhaustive-draw").into(),
            lines,
        });
    }

    if let Some(Event::AbortiveDraw { kind }) = events
        .iter()
        .find(|e| matches!(e, Event::AbortiveDraw { .. }))
    {
        return Some(HandResultSummary {
            title: t!("result-abortive-draw").into(),
            lines: vec![t!("result-kind", kind = abortive_label(*kind))],
        });
    }

    None
}

/// Summary for a loaded game whose hand had already ended (no event log for
/// that ending, only the reason).
pub fn summary_from_end_reason(reason: &HandEndReason, names: SeatNames) -> HandResultSummary {
    let seats = |seats: &[usize]| {
        let names: Vec<String> = seats.iter().map(|&seat| names.name(seat)).collect();
        names.join(", ")
    };
    let note = t!("result-ended-before").to_string();
    match reason {
        HandEndReason::Win { winners } => HandResultSummary {
            title: t!("result-won").into(),
            lines: vec![t!("result-winner", seats = seats(winners)), note],
        },
        HandEndReason::ExhaustiveDraw => HandResultSummary {
            title: t!("result-exhaustive-draw").into(),
            lines: vec![t!("result-no-winner").into(), note],
        },
        HandEndReason::AbortiveDraw(kind) => HandResultSummary {
            title: t!("result-abortive-draw").into(),
            lines: vec![t!("result-kind", kind = abortive_label(*kind)), note],
        },
    }
}

/// One line per seat whose score changed; "No change" when none did.
fn delta_lines(deltas: &[i32; 4], names: SeatNames) -> Vec<String> {
    let lines: Vec<String> = deltas
        .iter()
        .enumerate()
        .filter(|(_, delta)| **delta != 0)
        .map(|(seat, delta)| {
            let points = format!("{delta:+}");
            let change = t!("result-change", seat = names.name(seat), points = points);
            format!("  {change}")
        })
        .collect();
    if lines.is_empty() {
        vec![format!("  {}", t!("result-no-change"))]
    } else {
        lines
    }
}

/// `Tsumo`, or `Ron from West`.
fn win_type(scoring: &ScoringResult, names: SeatNames) -> String {
    match scoring.win_type {
        WinType::Tsumo => t!("win-tsumo").into(),
        WinType::Ron { from } => t!("win-ron", seat = names.wind(from)),
    }
}

/// `3 han, 40 fu`, with the limit reached if any: `5 han, 30 fu (Mangan)`.
fn total(scoring: &ScoringResult) -> String {
    let (han, fu) = (scoring.han, scoring.fu);
    match scoring.limit() {
        Some(limit) => t!("han-fu-limit", han = han, fu = fu, limit = limit),
        None => t!("han-fu", han = han, fu = fu),
    }
}

fn win_summary(
    seat: usize,
    scoring: &ScoringResult,
    adjusted: Option<[i32; 4]>,
    names: SeatNames,
) -> HandResultSummary {
    let mut lines = vec![
        t!("result-winner", seats = names.name(seat)),
        t!("result-win-type", how = win_type(scoring, names)),
        String::new(),
        t!("result-yaku").into(),
    ];
    for line in scoring.yaku_lines() {
        lines.push(format!("  {line}"));
    }
    for line in scoring.dora_lines() {
        lines.push(format!("  {line}"));
    }
    lines.push(String::new());
    lines.push(t!("result-total", total = total(scoring)));
    lines.push(String::new());
    lines.push(t!("result-payments").into());
    lines.extend(scoring.payments.iter().map(|payment| {
        let payment = t!(
            "result-payment",
            payer = names.name(payment.payer),
            payee = names.name(payment.payee),
            points = payment.points
        );
        format!("  {payment}")
    }));
    lines.push(String::new());
    lines.push(t!("result-changes").into());
    lines.extend(delta_lines(&adjusted.unwrap_or(scoring.deltas), names));
    HandResultSummary {
        title: t!("result-won").into(),
        lines,
    }
}

/// Double or triple ron: one compact block per winner, then the combined
/// score changes (the closest winner also took honba and riichi sticks).
fn multi_win_summary(
    wins: &[(usize, &ScoringResult)],
    adjusted: Option<[i32; 4]>,
    names: SeatNames,
) -> HandResultSummary {
    let mut lines = Vec::new();
    for (seat, scoring) in wins {
        lines.push(t!(
            "result-winner-of-several",
            seat = names.name(*seat),
            how = win_type(scoring, names),
            total = total(scoring)
        ));
        let yaku: Vec<String> = scoring
            .yaku_lines()
            .into_iter()
            .chain(scoring.dora_lines())
            .collect();
        lines.push(format!("  {}", yaku.join(", ")));
    }
    lines.push(String::new());
    lines.push(t!("result-changes").into());
    let combined = adjusted.unwrap_or_else(|| {
        let mut sum = [0; 4];
        for (_, scoring) in wins {
            for (total, delta) in sum.iter_mut().zip(scoring.deltas) {
                *total += delta;
            }
        }
        sum
    });
    lines.extend(delta_lines(&combined, names));
    HandResultSummary {
        title: if wins.len() == 3 {
            t!("result-triple-ron").into()
        } else {
            t!("result-double-ron").into()
        },
        lines,
    }
}
