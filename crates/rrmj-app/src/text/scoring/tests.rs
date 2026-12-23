use rrmj_core::scoring::WinType;

use super::*;

#[test]
fn every_yaku_and_dora_that_counted_with_its_han() {
    let mut scoring = ScoringResult {
        winner: 0,
        win_type: WinType::Tsumo,
        yaku: vec![Yaku::Honitsu, Yaku::HaiteiHoutei],
        dora: 2,
        ura_dora: 0,
        aka_dora: 1,
        han: 7,
        fu: 30,
        payments: Vec::new(),
        deltas: [0; 4],
        open: false,
        kiriage: false,
    };
    let closed = [
        "Honitsu (3 han)",
        "Haitei / Houtei (1 han)",
        "Dora: 2 han",
        "Aka-dora: 1 han",
    ];
    assert_eq!(han_lines(&scoring), closed);
    scoring.open = true;
    assert_eq!(han_lines(&scoring)[0], "Honitsu (2 han)");
    scoring.ura_dora = 3;
    assert_eq!(han_lines(&scoring)[3], "Ura-dora: 3 han");
    assert_eq!(scoring.limit().map(limit_name), Some("Haneman"));
}
