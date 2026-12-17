use rrmj_core::tile::Suit;

use super::*;

#[test]
fn a_red_five_matches_a_five_and_nothing_else() {
    let marks = |tile| Marks {
        matching: Some(tile),
        ..Marks::default()
    };
    let red = Tile::red_five(Suit::Pin);
    assert_eq!(
        face(Tile::pin(5), 0, &marks(red)).emphasis,
        Emphasis::Matched
    );
    assert_eq!(
        face(red, 0, &marks(Tile::pin(5))).emphasis,
        Emphasis::Matched
    );
    assert_eq!(
        face(Tile::sou(5), 0, &marks(Tile::pin(5))).emphasis,
        Emphasis::Plain
    );
    assert_eq!(
        face(Tile::pin(4), 0, &marks(Tile::pin(5))).emphasis,
        Emphasis::Plain
    );
}

#[test]
fn a_tile_gets_its_strongest_role() {
    let dora = [Tile::pin(4)];
    let plain = Marks {
        dora_indicators: &dora,
        ..Marks::default()
    };
    let five = face(Tile::pin(5), 0, &plain);
    assert_eq!(five.label, Tile::pin(5).to_string());
    assert_eq!(five.emphasis, Emphasis::Dora);
    let drawn = Marks {
        drawn: Some(0),
        ..plain
    };
    assert_eq!(face(Tile::pin(5), 0, &drawn).emphasis, Emphasis::Drawn);
    assert_eq!(
        face(Tile::pin(5), 1, &drawn).emphasis,
        Emphasis::Dora,
        "another index"
    );
    let selected = Marks {
        selected: Some(0),
        ..drawn
    };
    assert_eq!(
        face(Tile::pin(5), 0, &selected).emphasis,
        Emphasis::Selected
    );
    assert!(face(Tile::red_five(Suit::Pin), 0, &Marks::default()).red);
    assert_eq!(plain_faces_of(&[Tile::sou(1)]), [Emphasis::Plain]);
}

fn plain_faces_of(tiles: &[Tile]) -> Vec<Emphasis> {
    plain(tiles).iter().map(|f| f.emphasis).collect()
}

#[test]
fn kans_are_named_by_their_form() {
    assert_eq!(meld_kind(MeldKind::Kan(KanForm::Open)), "minkan");
    assert_eq!(meld_kind(MeldKind::Kan(KanForm::Closed)), "ankan");
    assert_eq!(meld_kind(MeldKind::Chi), "chi");
}
