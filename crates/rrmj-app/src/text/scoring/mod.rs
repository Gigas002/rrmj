//! What a win is worth, in words: the yaku, the dora, the limits.

use rrmj_core::scoring::{Limit, ScoringResult, Yaku};
use rrmj_i18n::t;

#[cfg(test)]
mod tests;

/// A yaku's name.
pub fn yaku_name(yaku: Yaku) -> &'static str {
    match yaku {
        Yaku::Riichi => t!("yaku-riichi"),
        Yaku::DoubleRiichi => t!("yaku-double-riichi"),
        Yaku::Ippatsu => t!("yaku-ippatsu"),
        Yaku::MenzenTsumo => t!("yaku-menzen-tsumo"),
        Yaku::Tanyao => t!("yaku-tanyao"),
        Yaku::Pinfu => t!("yaku-pinfu"),
        Yaku::Yakuhai => t!("yaku-yakuhai"),
        Yaku::Chiitoitsu => t!("yaku-chiitoitsu"),
        Yaku::Toitoi => t!("yaku-toitoi"),
        Yaku::Sanankou => t!("yaku-sanankou"),
        Yaku::Sankantsu => t!("yaku-sankantsu"),
        Yaku::SanshokuDoukou => t!("yaku-sanshoku-doukou"),
        Yaku::Shousangen => t!("yaku-shousangen"),
        Yaku::Honroutou => t!("yaku-honroutou"),
        Yaku::Iipeikou => t!("yaku-iipeikou"),
        Yaku::Ryanpeikou => t!("yaku-ryanpeikou"),
        Yaku::Sanshoku => t!("yaku-sanshoku"),
        Yaku::Ittsu => t!("yaku-ittsu"),
        Yaku::Honitsu => t!("yaku-honitsu"),
        Yaku::Chinitsu => t!("yaku-chinitsu"),
        Yaku::Chanta => t!("yaku-chanta"),
        Yaku::Junchan => t!("yaku-junchan"),
        Yaku::HaiteiHoutei => t!("yaku-haitei-houtei"),
        Yaku::Rinshan => t!("yaku-rinshan"),
        Yaku::Chankan => t!("yaku-chankan"),
        Yaku::Renhou => t!("yaku-renhou"),
        Yaku::TenhouChiihou => t!("yaku-tenhou-chiihou"),
        Yaku::Kokushi => t!("yaku-kokushi"),
        Yaku::Suuankou => t!("yaku-suuankou"),
        Yaku::Daisangen => t!("yaku-daisangen"),
        Yaku::Shousuushii => t!("yaku-shousuushii"),
        Yaku::Daisuushii => t!("yaku-daisuushii"),
        Yaku::Chuuren => t!("yaku-chuuren"),
        Yaku::Ryuuiisou => t!("yaku-ryuuiisou"),
        Yaku::Suukantsu => t!("yaku-suukantsu"),
        Yaku::Tsuuiisou => t!("yaku-tsuuiisou"),
        Yaku::Chinroutou => t!("yaku-chinroutou"),
    }
}

/// A limit's name.
pub fn limit_name(limit: Limit) -> &'static str {
    match limit {
        Limit::Mangan => t!("limit-mangan"),
        Limit::Haneman => t!("limit-haneman"),
        Limit::Baiman => t!("limit-baiman"),
        Limit::Sanbaiman => t!("limit-sanbaiman"),
        Limit::Yakuman => t!("limit-yakuman"),
    }
}

/// One line per yaku and per kind of dora that counted: `Riichi (1 han)`, `Dora: 2 han`.
pub fn han_lines(scoring: &ScoringResult) -> Vec<String> {
    let yaku = scoring.yaku_han();
    let mut lines: Vec<String> = yaku
        .map(|(yaku, han)| t!("yaku-han", yaku = yaku_name(yaku), han = han))
        .collect();
    if scoring.dora > 0 {
        lines.push(t!("dora-han", han = scoring.dora));
    }
    if scoring.ura_dora > 0 {
        lines.push(t!("ura-dora-han", han = scoring.ura_dora));
    }
    if scoring.aka_dora > 0 {
        lines.push(t!("aka-dora-han", han = scoring.aka_dora));
    }
    lines
}
