use bevy::color::Alpha;

use super::*;

#[test]
fn parlour_palette_colors_are_distinct_and_opaque() {
    assert_ne!(FELT, WALNUT);
    assert_ne!(GOLD, VERMILION);
    assert_ne!(IVORY, INK);
    assert_eq!(FELT.alpha(), 1.0);
    assert_eq!(GOLD.alpha(), 1.0);
}
