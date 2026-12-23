/// A limit: from here on the points no longer grow with every han.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    /// 5 han, or enough fu with 3 or 4.
    Mangan,
    /// 6 or 7 han.
    Haneman,
    /// 8 to 10 han.
    Baiman,
    /// 11 or 12 han.
    Sanbaiman,
    /// 13 han or more.
    Yakuman,
}

/// The limit `han` and `fu` reach; none below mangan. With `kiriage`, 4 han 30 fu and 3 han
/// 60 fu are mangan.
pub(crate) fn limit(han: u8, fu: u8, kiriage: bool) -> Option<Limit> {
    let mangan = (han == 4 && fu >= 40)
        || (han == 3 && fu >= 70)
        || (kiriage && ((han == 4 && fu >= 30) || (han == 3 && fu >= 60)));
    match han {
        13.. => Some(Limit::Yakuman),
        11..=12 => Some(Limit::Sanbaiman),
        8..=10 => Some(Limit::Baiman),
        6..=7 => Some(Limit::Haneman),
        5 => Some(Limit::Mangan),
        _ => mangan.then_some(Limit::Mangan),
    }
}

/// Basic points; `kiriage` rounds 4 han 30 fu and 3 han 60 fu up to mangan.
pub(crate) fn base_points(han: u8, fu: u8, kiriage: bool) -> i32 {
    match limit(han, fu, kiriage) {
        None => fu as i32 * 2i32.pow((han + 2) as u32),
        Some(Limit::Mangan) => 2_000,
        Some(Limit::Haneman) => 3_000,
        Some(Limit::Baiman) => 4_000,
        Some(Limit::Sanbaiman) => 6_000,
        Some(Limit::Yakuman) => 8_000,
    }
}
