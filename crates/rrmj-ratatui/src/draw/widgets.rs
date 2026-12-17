use ratatui::text::{Line, Span};
use rrmj_core::hand::Meld;
use rrmj_core::rules::is_hand_dora;
use rrmj_core::tile::Tile;
use rrmj_ratatui_ui::atoms::badge::Badge;
use rrmj_ratatui_ui::atoms::tile::{Emphasis, TileFace};
use rrmj_ratatui_ui::molecules::tile_row;
use rrmj_ratatui_ui::tokens::theme::Theme;
use rrmj_ratatui_ui::tokens::tone::Tone;

use crate::draw::render::{meld_kind_label, tile_label};

#[cfg(test)]
mod tests;

/// Per-tile emphasis flags for hand, meld, and river rendering.
#[derive(Debug, Clone, Copy, Default)]
pub struct TileHighlight<'a> {
    pub selected: bool,
    pub drawn: bool,
    pub match_tile: Option<Tile>,
    pub recent_discard: bool,
    pub dora_indicators: &'a [Tile],
    pub aka_dora: bool,
}

/// Whether `candidate` should receive match emphasis for `reference` (aka ↔ normal five).
pub(crate) fn tile_matches_highlight(reference: Tile, candidate: Tile) -> bool {
    reference.matches_identity(candidate)
}

/// The tile as the design system draws it, with its role on the table.
pub fn tile_face(tile: Tile, highlight: TileHighlight<'_>) -> TileFace {
    let matched = highlight
        .match_tile
        .is_some_and(|m| tile_matches_highlight(m, tile));
    let is_dora = is_hand_dora(tile, highlight.dora_indicators, highlight.aka_dora);
    TileFace::new(tile_label(tile), tile.is_red()).emphasis(Emphasis::strongest(
        highlight.selected,
        highlight.recent_discard,
        highlight.drawn,
        matched,
        is_dora,
    ))
}

pub fn tile_span(tile: Tile, theme: &Theme, highlight: TileHighlight<'_>) -> Span<'static> {
    tile_face(tile, highlight).span(theme)
}

pub fn tiles_line(tiles: &[Tile], theme: &Theme, ctx: TilesLineContext<'_>) -> Line<'static> {
    let faces: Vec<TileFace> = tiles
        .iter()
        .enumerate()
        .map(|(i, t)| {
            tile_face(
                *t,
                TileHighlight {
                    selected: ctx.selected == Some(i),
                    drawn: ctx.drawn == Some(i),
                    match_tile: ctx.match_tile,
                    recent_discard: ctx.recent_index == Some(i),
                    dora_indicators: ctx.dora_indicators,
                    aka_dora: ctx.aka_dora,
                },
            )
        })
        .collect();
    tile_row::line(None, &faces, "", theme)
}

/// River / hand line context for [`tiles_line`].
#[derive(Debug, Clone, Copy, Default)]
pub struct TilesLineContext<'a> {
    pub selected: Option<usize>,
    pub drawn: Option<usize>,
    pub match_tile: Option<Tile>,
    pub recent_index: Option<usize>,
    pub dora_indicators: &'a [Tile],
    pub aka_dora: bool,
}

impl<'a> TilesLineContext<'a> {
    pub const fn empty() -> Self {
        Self {
            selected: None,
            drawn: None,
            match_tile: None,
            recent_index: None,
            dora_indicators: &[],
            aka_dora: false,
        }
    }
}

pub fn meld_line(
    meld: &Meld,
    theme: &Theme,
    dora_indicators: &[Tile],
    aka_dora: bool,
) -> Line<'static> {
    let kind = meld_kind_label(meld.kind());
    let highlight = TileHighlight {
        dora_indicators,
        aka_dora,
        ..TileHighlight::default()
    };
    let faces: Vec<TileFace> = meld
        .tiles()
        .iter()
        .map(|tile| tile_face(*tile, highlight))
        .collect();
    tile_row::line(
        Some(Span::styled(format!("{kind}: "), theme.text_style())),
        &faces,
        "",
        theme,
    )
}

pub fn riichi_badge(theme: &Theme, pulsing: bool) -> Span<'static> {
    Badge::new("RIICHI", Tone::Riichi)
        .pulsing(pulsing)
        .span(theme)
}

pub fn muted_span(text: impl Into<String>, theme: &Theme) -> Span<'static> {
    Span::styled(text.into(), theme.muted_style())
}
