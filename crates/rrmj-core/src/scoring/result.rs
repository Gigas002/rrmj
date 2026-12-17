/// How a hand was won.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "type", rename_all = "snake_case"))]
pub enum WinType {
    /// On the winner's own draw.
    Tsumo,
    /// On another seat's discard.
    Ron {
        /// The seat that discarded the winning tile.
        from: usize,
    },
}

/// A yaku: a pattern a winning hand needs at least one of, worth han (docs/RULES.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum Yaku {
    /// Riichi: declared with a closed hand in tenpai.
    Riichi,
    /// Double riichi: riichi on the first turn, uninterrupted by calls.
    DoubleRiichi,
    /// Ippatsu: a win within a turn of riichi, uninterrupted by calls.
    Ippatsu,
    /// Menzen tsumo: a closed hand won on its own draw.
    MenzenTsumo,
    /// Tanyao: simples only, no terminals or honors.
    Tanyao,
    /// Pinfu: a closed hand of runs, a pair that scores no fu, and a two-sided wait.
    Pinfu,
    /// Yakuhai: a triplet or quad of dragons, the round wind or the seat's wind.
    Yakuhai,
    /// Chiitoitsu: seven pairs.
    Chiitoitsu,
    /// Toitoi: four triplets or quads.
    Toitoi,
    /// Sanankou: three concealed triplets.
    Sanankou,
    /// Sankantsu: three quads.
    Sankantsu,
    /// Sanshoku doukou: the same triplet in all three suits.
    SanshokuDoukou,
    /// Shousangen: two dragon triplets and a dragon pair.
    Shousangen,
    /// Honroutou: terminals and honors only.
    Honroutou,
    /// Iipeikou: two identical runs in a closed hand.
    Iipeikou,
    /// Ryanpeikou: two pairs of identical runs in a closed hand.
    Ryanpeikou,
    /// Sanshoku doujun: the same run in all three suits.
    Sanshoku,
    /// Ittsu: 1-2-3, 4-5-6 and 7-8-9 of one suit.
    Ittsu,
    /// Honitsu: one suit with honors.
    Honitsu,
    /// Chinitsu: one suit, no honors.
    Chinitsu,
    /// Chanta: a terminal or honor in every set and the pair.
    Chanta,
    /// Junchan: a terminal in every set and the pair, no honors.
    Junchan,
    /// Haitei or houtei: a win on the last tile of the wall, drawn or discarded.
    HaiteiHoutei,
    /// Rinshan kaihou: a win on the replacement tile after a kan.
    Rinshan,
    /// Chankan: a win on the tile another seat adds to its pon.
    Chankan,
    /// Renhou: a ron before the seat's first draw, uninterrupted by calls.
    Renhou,
    /// Tenhou or chiihou: the dealer's win on the deal, or another seat's on its first draw.
    TenhouChiihou,
    /// Kokushi musou: one of each terminal and honor, one of them paired.
    Kokushi,
    /// Suuankou: four concealed triplets.
    Suuankou,
    /// Daisangen: three dragon triplets.
    Daisangen,
    /// Shousuushii: three wind triplets and a wind pair.
    Shousuushii,
    /// Daisuushii: four wind triplets (a double yakuman).
    Daisuushii,
    /// Chuuren poutou: 1112345678999 of one suit plus one more of it, closed.
    Chuuren,
    /// Ryuuiisou: green tiles only (2, 3, 4, 6, 8 of sou and the green dragon).
    Ryuuiisou,
    /// Suukantsu: four quads.
    Suukantsu,
    /// Tsuuiisou: honors only.
    Tsuuiisou,
    /// Chinroutou: terminals only.
    Chinroutou,
    /// Dora, as a yaku-list entry (0 han: the count is [`ScoringResult::dora`]).
    Dora,
    /// Ura-dora, as a yaku-list entry (0 han: the count is [`ScoringResult::ura_dora`]).
    UraDora,
    /// Red fives, as a yaku-list entry (0 han: the count is [`ScoringResult::aka_dora`]).
    AkaDora,
}

impl Yaku {
    /// Closed-hand han before the open −1 penalty on eligible yaku.
    pub const fn closed_han(self) -> u8 {
        match self {
            Self::Riichi
            | Self::Ippatsu
            | Self::MenzenTsumo
            | Self::Tanyao
            | Self::Pinfu
            | Self::Yakuhai
            | Self::Iipeikou => 1,
            Self::DoubleRiichi => 2,
            Self::Chiitoitsu | Self::Toitoi | Self::Sanshoku | Self::Ittsu | Self::Chanta => 2,
            Self::Sanankou
            | Self::Sankantsu
            | Self::SanshokuDoukou
            | Self::Shousangen
            | Self::Honroutou => 2,
            Self::Honitsu | Self::Junchan | Self::Ryanpeikou => 3,
            Self::Chinitsu => 6,
            Self::HaiteiHoutei | Self::Rinshan | Self::Chankan => 1,
            Self::Renhou => 5,
            Self::TenhouChiihou => 13,
            Self::Kokushi
            | Self::Suuankou
            | Self::Daisangen
            | Self::Shousuushii
            | Self::Chuuren
            | Self::Ryuuiisou
            | Self::Suukantsu
            | Self::Tsuuiisou
            | Self::Chinroutou => 13,
            Self::Daisuushii => 26,
            Self::Dora | Self::UraDora | Self::AkaDora => 0,
        }
    }

    /// Whether this yaku is a limit hand (yakuman band).
    pub const fn is_yakuman(self) -> bool {
        matches!(
            self,
            Self::TenhouChiihou
                | Self::Kokushi
                | Self::Suuankou
                | Self::Daisangen
                | Self::Shousuushii
                | Self::Daisuushii
                | Self::Chuuren
                | Self::Ryuuiisou
                | Self::Suukantsu
                | Self::Tsuuiisou
                | Self::Chinroutou
        )
    }

    /// Its han in a closed hand; see [`Yaku::open_han_penalty`] for an open one.
    pub const fn han(self) -> u8 {
        self.closed_han()
    }

    /// Whether it is worth one han less in an open hand.
    pub const fn open_han_penalty(self) -> bool {
        matches!(
            self,
            Self::Sanshoku
                | Self::Ittsu
                | Self::Honitsu
                | Self::Chinitsu
                | Self::Chanta
                | Self::Junchan
        )
    }

    /// Its name, as the player sees it.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Riichi => "Riichi",
            Self::DoubleRiichi => "Double riichi",
            Self::Ippatsu => "Ippatsu",
            Self::MenzenTsumo => "Menzen tsumo",
            Self::Tanyao => "Tanyao",
            Self::Pinfu => "Pinfu",
            Self::Yakuhai => "Yakuhai",
            Self::Chiitoitsu => "Chiitoitsu",
            Self::Toitoi => "Toitoi",
            Self::Sanankou => "Sanankou",
            Self::Sankantsu => "Sankantsu",
            Self::SanshokuDoukou => "Sanshoku doukou",
            Self::Shousangen => "Shousangen",
            Self::Honroutou => "Honroutou",
            Self::Iipeikou => "Iipeikou",
            Self::Ryanpeikou => "Ryanpeikou",
            Self::Sanshoku => "Sanshoku doujun",
            Self::Ittsu => "Ittsu",
            Self::Honitsu => "Honitsu",
            Self::Chinitsu => "Chinitsu",
            Self::Chanta => "Chanta",
            Self::Junchan => "Junchan",
            Self::HaiteiHoutei => "Haitei / Houtei",
            Self::Rinshan => "Rinshan kaihou",
            Self::Chankan => "Chankan",
            Self::Renhou => "Renhou",
            Self::TenhouChiihou => "Tenhou / Chiihou",
            Self::Kokushi => "Kokushi musou",
            Self::Suuankou => "Suuankou",
            Self::Daisangen => "Daisangen",
            Self::Shousuushii => "Shousuushii",
            Self::Daisuushii => "Daisuushii",
            Self::Chuuren => "Chuuren poutou",
            Self::Ryuuiisou => "Ryuuiisou",
            Self::Suukantsu => "Suukantsu",
            Self::Tsuuiisou => "Tsuuiisou",
            Self::Chinroutou => "Chinroutou",
            Self::Dora => "Dora",
            Self::UraDora => "Ura-dora",
            Self::AkaDora => "Aka-dora",
        }
    }
}

/// Points one seat pays another for a win.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Payment {
    /// The seat that pays.
    pub payer: usize,
    /// The seat that is paid.
    pub payee: usize,
    /// The points.
    pub points: i32,
}

/// A seat's change of score.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScoreDelta {
    /// The seat.
    pub seat: usize,
    /// The change, plus or minus.
    pub delta: i32,
}

/// A win, scored: who, how, the yaku, han and fu, and who pays what.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ScoringResult {
    /// The winning seat.
    pub winner: usize,
    /// Tsumo or ron.
    pub win_type: WinType,
    /// The yaku it scored.
    pub yaku: Vec<Yaku>,
    /// Dora han.
    pub dora: u8,
    /// Ura-dora han (riichi only).
    pub ura_dora: u8,
    /// Red-five han.
    pub aka_dora: u8,
    /// Total han, dora included.
    pub han: u8,
    /// Fu, rounded.
    pub fu: u8,
    /// Each payment.
    pub payments: Vec<Payment>,
    /// Each seat's score change, by seat: the payments, plus the honba and the table's riichi
    /// sticks when this win collects them.
    pub deltas: [i32; 4],
    /// The winning hand had called melds (open −1 han applied).
    #[cfg_attr(feature = "serde", serde(default))]
    pub open: bool,
    /// Kiriage mangan was on when this hand was scored.
    #[cfg_attr(feature = "serde", serde(default))]
    pub kiriage: bool,
}

impl ScoringResult {
    /// `Tsumo`, or `Ron (from seat N)` counting seats from 1.
    pub fn win_type_label(&self) -> String {
        match self.win_type {
            WinType::Tsumo => "Tsumo".into(),
            WinType::Ron { from } => format!("Ron (from seat {})", from + 1),
        }
    }

    /// The limit band its han and fu reach: `Normal` below mangan, then `Mangan` ... `Yakuman`.
    pub fn limit_label(&self) -> &'static str {
        crate::scoring::limit_band_label(self.han, self.fu, self.kiriage)
    }

    /// One line per yaku with its han, the open-hand penalty applied.
    pub fn yaku_lines(&self) -> Vec<String> {
        self.yaku
            .iter()
            .map(|yaku| {
                let han = if self.open && yaku.open_han_penalty() {
                    yaku.closed_han().saturating_sub(1)
                } else {
                    yaku.closed_han()
                };
                format!("{} ({han} han)", yaku.label())
            })
            .collect()
    }

    /// One line per kind of dora that counted.
    pub fn dora_lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        if self.dora > 0 {
            lines.push(format!("Dora: {} han", self.dora));
        }
        if self.ura_dora > 0 {
            lines.push(format!("Ura-dora: {} han", self.ura_dora));
        }
        if self.aka_dora > 0 {
            lines.push(format!("Aka-dora: {} han", self.aka_dora));
        }
        lines
    }

    /// One line per payment: who pays whom, counting seats from 1.
    pub fn payment_lines(&self) -> Vec<String> {
        self.payments
            .iter()
            .map(|payment| {
                format!(
                    "Seat {} → seat {}: {} pts",
                    payment.payer + 1,
                    payment.payee + 1,
                    payment.points
                )
            })
            .collect()
    }

    /// One line per seat whose score changed, counting seats from 1.
    pub fn delta_lines(&self) -> Vec<String> {
        self.deltas
            .iter()
            .enumerate()
            .filter(|(_, delta)| **delta != 0)
            .map(|(seat, delta)| format!("Seat {}: {:+}", seat + 1, delta))
            .collect()
    }
}
