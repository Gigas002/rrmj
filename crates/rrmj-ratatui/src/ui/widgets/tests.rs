use rrmj_core::tile::{Suit, Tile};

use super::tile_matches_highlight;

#[test]
fn highlight_matches_red_and_normal_five() {
    let red = Tile::red_five(Suit::Pin);
    let normal = Tile::pin(5);
    assert!(tile_matches_highlight(red, normal));
    assert!(tile_matches_highlight(normal, red));
}

#[test]
fn highlight_distinguishes_different_suits() {
    let pin5 = Tile::pin(5);
    let sou5 = Tile::sou(5);
    assert!(!tile_matches_highlight(pin5, sou5));
}

#[test]
fn highlight_distinguishes_different_ranks() {
    let pin4 = Tile::pin(4);
    let pin5 = Tile::pin(5);
    assert!(!tile_matches_highlight(pin4, pin5));
}

#[test]
fn a_tile_gets_its_strongest_role() {
    use rrmj_ratatui_ui::atoms::tile::Emphasis;

    use super::{TileHighlight, tile_face};

    let dora = [Tile::pin(4)];
    let plain = TileHighlight {
        dora_indicators: &dora,
        ..TileHighlight::default()
    };
    let face = tile_face(Tile::pin(5), plain);
    assert_eq!(face.label, Tile::pin(5).to_string());
    assert_eq!(face.emphasis, Emphasis::Dora);
    let drawn = TileHighlight {
        drawn: true,
        ..plain
    };
    assert_eq!(tile_face(Tile::pin(5), drawn).emphasis, Emphasis::Drawn);
    let selected = TileHighlight {
        selected: true,
        ..drawn
    };
    assert_eq!(
        tile_face(Tile::pin(5), selected).emphasis,
        Emphasis::Selected
    );
    let red = tile_face(Tile::red_five(Suit::Pin), TileHighlight::default());
    assert!(red.red);
    assert_eq!(
        tile_face(Tile::sou(1), TileHighlight::default()).emphasis,
        Emphasis::Plain
    );
}
