//! What the human may do now, each with its key: `Pon (o)`, the chi to choose from, the
//! time left; or that the table waits on others.
//!
//! ```text
//! ┌ Actions ──────────────────────────────────┐
//! │ Time left: 4 s  Ron (r)  Chi (c)  Pass (p) │
//! │ > chi 1: 3m 4m 5m    chi 2: 4m 5m 6m       │
//! │ Left/Right or c choose chi, Enter confirm  │
//! └───────────────────────────────────────────┘
//! ```

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use rrmj_app::ActionMenu;
use rrmj_ratatui_ui::atoms::tile::TileFace;
use rrmj_ratatui_ui::molecules::{flow, tile_row};
use rrmj_ratatui_ui::tokens::theme::Theme;
use rrmj_ratatui_ui::tokens::tone::Tone;

use crate::ui::input::{BindAction, Keybinds, format_chord};
use crate::widgets::tiles;

#[cfg(test)]
mod tests;

/// What the human is choosing, if anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choosing {
    /// Nothing: the actions are listed.
    Nothing,
    /// A tile of the hand (to discard, to riichi with, to kan).
    Tile,
    /// Which pon to add a fourth tile to, the cursor on one.
    AddedKan(usize),
    /// Which chi to call, the cursor on one.
    Chi(usize),
}

/// One piece of the bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionLine {
    /// An action and its key, in a tone: `Ron (r)` stands out, `Pass (p)` is calm.
    Action {
        /// What it does.
        label: String,
        /// Its key.
        key: String,
        /// How it looks.
        tone: Tone,
    },
    /// A chi to choose: its number and tiles.
    Chi {
        /// Its number, from 1.
        number: usize,
        /// Its tiles.
        tiles: Vec<TileFace>,
        /// Whether the cursor is on it.
        selected: bool,
    },
    /// A pon to add a fourth tile to.
    Meld {
        /// What it says: `meld 1 (open pon #2)`.
        text: String,
        /// Whether the cursor is on it.
        selected: bool,
    },
    /// The time left, in the status tone.
    Timer(String),
    /// Muted text: how to choose, or that the table waits.
    Hint(String),
}

/// What the bar shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// Its pieces, in order.
    pub lines: Vec<ActionLine>,
}

fn key(keys: &Keybinds, action: BindAction) -> String {
    format_chord(keys.chord(action))
}

fn action(keys: &Keybinds, label: &str, bound: BindAction, tone: Tone) -> ActionLine {
    ActionLine::Action {
        label: label.into(),
        key: key(keys, bound),
        tone,
    }
}

/// How to step through choices and confirm or cancel: `Left/Right choose tile, ...`.
fn choose_hint(keys: &Keybinds, what: &str, also: Option<BindAction>) -> ActionLine {
    let also = also
        .map(|a| format!(" or {}", key(keys, a)))
        .unwrap_or_default();
    ActionLine::Hint(format!(
        "{}/{}{also} choose {what}, {} confirm, {} cancel",
        key(keys, BindAction::TilePrev),
        key(keys, BindAction::TileNext),
        key(keys, BindAction::Confirm),
        key(keys, BindAction::Back),
    ))
}

/// The bar for `menu` while the human must decide (`pending`), choosing `choosing`, with
/// `timer` left; while it isn't, that the table waits.
pub fn props(
    menu: &ActionMenu,
    pending: bool,
    choosing: Choosing,
    timer: Option<String>,
    keys: &Keybinds,
) -> Props {
    if !pending {
        return Props {
            lines: vec![ActionLine::Hint(waiting(keys))],
        };
    }
    let mut lines = Vec::new();
    if let Some(timer) = timer {
        lines.push(ActionLine::Timer(format!("Time left: {timer}")));
    }
    if menu.is_reaction() {
        if menu.can_ron {
            lines.push(action(keys, "Ron", BindAction::Ron, Tone::Danger));
        }
        if menu.can_pon {
            lines.push(action(keys, "Pon", BindAction::Pon, Tone::Text));
        }
        if !menu.chi.is_empty() {
            lines.push(action(keys, "Chi", BindAction::Chi, Tone::Text));
            let cursor = match choosing {
                Choosing::Chi(cursor) => Some(cursor),
                _ => None,
            };
            lines.extend(menu.chi.iter().enumerate().map(|(i, chi)| ActionLine::Chi {
                number: i + 1,
                tiles: tiles::plain(chi),
                selected: cursor == Some(i),
            }));
            if cursor.is_some() {
                lines.push(choose_hint(keys, "chi", Some(BindAction::Chi)));
            }
        }
        if menu.can_open_kan {
            lines.push(action(keys, "Open kan", BindAction::OpenKan, Tone::Text));
        }
        if menu.can_pass {
            lines.push(action(keys, "Pass", BindAction::Pass, Tone::Safe));
        }
        return Props { lines };
    }
    if menu.can_tsumo {
        lines.push(action(keys, "Tsumo", BindAction::Tsumo, Tone::Text));
    }
    if !menu.riichi.is_empty() {
        lines.push(action(keys, "Riichi", BindAction::Riichi, Tone::Text));
    }
    if !menu.closed_kans.is_empty() {
        lines.push(action(
            keys,
            "Closed kan",
            BindAction::ClosedKan,
            Tone::Text,
        ));
    }
    if !menu.kakan.is_empty() {
        lines.push(action(keys, "Added kan", BindAction::Kakan, Tone::Text));
        if let Choosing::AddedKan(cursor) = choosing {
            lines.extend(
                menu.kakan
                    .iter()
                    .enumerate()
                    .map(|(i, meld)| ActionLine::Meld {
                        text: format!("meld {} (open pon #{})", i + 1, meld + 1),
                        selected: cursor == i,
                    }),
            );
        }
    }
    if menu.can_abort_nine_terminals {
        lines.push(action(
            keys,
            "Abort (9 terminals)",
            BindAction::AbortNineTerminals,
            Tone::Text,
        ));
    }
    if !menu.discards.is_empty() {
        lines.push(action(keys, "Discard", BindAction::Discard, Tone::Text));
        if matches!(choosing, Choosing::Tile | Choosing::AddedKan(_)) {
            lines.push(choose_hint(keys, "tile", None));
        }
    }
    Props { lines }
}

/// What the bar and the status line say while the table waits on others.
pub fn waiting(keys: &Keybinds) -> String {
    format!(
        "Waiting…  ({} pause, {} main menu)",
        key(keys, BindAction::Back),
        key(keys, BindAction::MainMenu)
    )
}

/// The piece `line` as it is drawn.
pub fn line(line: &ActionLine, theme: &Theme) -> Line<'static> {
    match line {
        ActionLine::Action { label, key, tone } => Line::from(Span::styled(
            format!("{label} ({key})"),
            tone.style(theme, false),
        )),
        ActionLine::Chi {
            number,
            tiles,
            selected,
        } => {
            let mark = if *selected { "> " } else { "  " };
            let prefix = Span::raw(format!("{mark}chi {number}: "));
            tile_row::line(Some(prefix), tiles, theme)
        }
        ActionLine::Meld { text, selected } => {
            let (mark, style) = if *selected {
                ("> ", theme.menu_selected_style())
            } else {
                ("  ", theme.muted_style())
            };
            Line::from(Span::styled(format!("{mark}{text}"), style))
        }
        ActionLine::Timer(text) => Line::from(Span::styled(text.clone(), theme.status_style())),
        ActionLine::Hint(text) => Line::from(Span::styled(text.clone(), theme.muted_style())),
    }
}

/// The bar's rows, `width` cells wide: the time left and the actions one after the other,
/// then the choices, then how to choose.
pub fn rows(props: &Props, theme: &Theme, width: usize) -> Vec<Line<'static>> {
    let (mut actions, mut choices, mut hints) = (Vec::new(), Vec::new(), Vec::new());
    for piece in &props.lines {
        let group = match piece {
            ActionLine::Timer(_) | ActionLine::Action { .. } => &mut actions,
            ActionLine::Chi { .. } | ActionLine::Meld { .. } => &mut choices,
            ActionLine::Hint(_) => &mut hints,
        };
        group.push(line(piece, theme));
    }
    let mut rows = flow::lines(actions, "  ", width);
    rows.extend(flow::lines(choices, "  ", width));
    rows.extend(hints);
    rows
}

/// Draws the bar over `area`.
pub fn render(props: &Props, theme: &Theme, frame: &mut Frame, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(theme.block_style())
        .title("Actions");
    let rows = rows(props, theme, usize::from(block.inner(area).width));
    frame.render_widget(
        Paragraph::new(rows).wrap(Wrap { trim: false }).block(block),
        area,
    );
}
