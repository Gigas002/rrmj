//! Traditional Riichi Parlour colour palette (Penpot `01 Tokens`).

#[cfg(test)]
mod tests;

use bevy::color::Color;

macro_rules! colors {
    ($($doc:literal $name:ident = $rgb:literal),* $(,)?) => {$(
        #[doc = $doc]
        pub const $name: Color = Color::srgb_u8(
            (($rgb >> 16) & 0xFF) as u8,
            (($rgb >> 8) & 0xFF) as u8,
            ($rgb & 0xFF) as u8,
        );
    )*}
}

colors! {
    "Outer baize shadow / viewport backdrop (`#092920`)."
    FELT_DEEP = 0x092920,
    "Main baize tabletop felt (`#0D3B2E`)."
    FELT = 0x0D3B2E,
    "Center compass and dead-wall well (`#0B3025`)."
    FELT_CENTER = 0x0B3025,
    "Walnut / lacquer panel background (`#1B1410`)."
    WALNUT = 0x1B1410,
    "Elevated card / focused button fill (`#291F18`)."
    WALNUT_RAISED = 0x291F18,
    "Hovered control surface (`#362920`)."
    WALNUT_HOVER = 0x362920,
    "Pressed control surface (`#47362A`)."
    WALNUT_PRESS = 0x47362A,
    "Brass-wood border and hairline divider (`#5C4735`)."
    TRIM = 0x5C4735,
    "Primary text and ivory tile face (`#F6F1E3`)."
    IVORY = 0xF6F1E3,
    "Tile bevel and bottom lip (`#DDD2B8`)."
    IVORY_EDGE = 0xDDD2B8,
    "Focus ring, dealer mark, active highlight, dora glow (`#E5B85C`)."
    GOLD = 0xE5B85C,
    "Secondary warm gold accent (`#C9933B`)."
    AMBER = 0xC9933B,
    "Red fives, riichi dot, ron/tsumo/danger accent (`#D94436`)."
    VERMILION = 0xD94436,
    "Positive delta, call accent, wall meter fill (`#4EA885`)."
    JADE = 0x4EA885,
    "Secondary body text on felt and walnut (`#B8C7BE`)."
    MIST = 0xB8C7BE,
    "Muted and disabled text (`#7D8F86`)."
    QUIET = 0x7D8F86,
    "Dark ink for fallback tile faces (`#1E1B18`)."
    INK = 0x1E1B18,
    "Call button dark jade fill (`#164A37`)."
    CALL_BG = 0x164A37,
    "Danger / riichi / win button dark vermilion fill (`#5A1F1A`)."
    DANGER_BG = 0x5A1F1A,
    "Dealer badge warm umber fill (`#3B2D14`)."
    DEALER_BG = 0x3B2D14,
    "Furiten badge dark rust fill (`#4D2614`)."
    FURITEN_BG = 0x4D2614,
    "Furiten warning text (`#FFAC8D`)."
    FURITEN_FG = 0xFFAC8D,
}
