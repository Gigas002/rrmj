use super::*;

#[test]
fn spacing_scale_is_strictly_increasing() {
    for pair in SPACE.windows(2) {
        assert!(pair[0] < pair[1]);
    }
    assert!(TILE_HAND.0 > TILE_RIVER.0);
    assert!(TILE_HAND.1 > TILE_RIVER.1);
}
