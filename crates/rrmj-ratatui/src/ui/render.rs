use rrmj_core::hand::{KanForm, MeldKind};
use rrmj_core::tile::Tile;

pub fn tile_label(tile: Tile) -> String {
    tile.to_string()
}

pub fn meld_kind_label(kind: MeldKind) -> &'static str {
    match kind {
        MeldKind::Chi => "chi",
        MeldKind::Pon => "pon",
        MeldKind::Kan(KanForm::Open) => "minkan",
        MeldKind::Kan(KanForm::Closed) => "ankan",
    }
}
