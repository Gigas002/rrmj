//! The frame every menu screen shares: the title art, a titled box of lines in its middle,
//! and the key hints under it.
//!
//! ```text
//! ┌ rrmj ──────────────────────────────┐
//! │        ██████  ██████  ███ ...     │
//! └────────────────────────────────────┘
//! ┌ Main menu ─────────────────────────┐
//! │           > Start game             │
//! │             Load game              │
//! └────────────────────────────────────┘
//!   Up/Down navigate  Enter select  h help
//! ```

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use rrmj_ratatui_ui::atoms::hint::Hint;
use rrmj_ratatui_ui::atoms::menu_item::MenuItem;
use rrmj_ratatui_ui::molecules::hints::Hints;
use rrmj_ratatui_ui::molecules::scroll_view::offset_showing;
use rrmj_ratatui_ui::tokens::theme::Theme;

#[cfg(test)]
mod tests;

/// The title art.
pub const LOGO: &str = r"
 ██████  ██████  ███    ███   ███
 ██   ██ ██   ██ ████  ████    ██
 ██████  ██████  ██ ████ ██    ██
 ██   ██ ██   ██ ██  ██  ██ ██ ██
 ██   ██ ██   ██ ██      ██  ████
";

/// One line in the box.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuLine {
    /// An entry: its label, an optional detail after a dash, whether it is selected.
    Item {
        /// What it says.
        label: String,
        /// More about it, in the hint tone.
        detail: Option<String>,
        /// Whether the cursor is on it.
        selected: bool,
    },
    /// Plain text.
    Text(String),
    /// Text in the hint tone.
    Hint(String),
    /// An empty line.
    Blank,
}

/// What the frame shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// The box's title.
    pub title: String,
    /// Its lines, centred.
    pub lines: Vec<MenuLine>,
    /// The hints under it.
    pub hints: Vec<Hint>,
}

/// The line `line` is drawn as.
pub fn line(line: &MenuLine, theme: &Theme) -> Line<'static> {
    match line {
        MenuLine::Item {
            label,
            detail,
            selected,
        } => {
            let mut drawn = MenuItem::new(label.clone(), *selected).line(theme);
            if let Some(detail) = detail {
                drawn.spans.push(Span::raw(" — "));
                drawn
                    .spans
                    .push(Span::styled(detail.clone(), theme.hint_style()));
            }
            drawn
        }
        MenuLine::Text(text) => Line::from(text.clone()),
        MenuLine::Hint(text) => Line::from(Span::styled(text.clone(), theme.hint_style())),
        MenuLine::Blank => Line::from(""),
    }
}

/// The art's height, frame included.
const ART: u16 = 8;

/// The heights of the art and the hints in `height` rows, around a menu of `lines` lines.
/// The art gives way to a menu that needs its rows, and the hints' empty rows do too.
fn heights(height: u16, lines: usize) -> (u16, u16) {
    let menu = u16::try_from(lines).unwrap_or(u16::MAX).saturating_add(2);
    if height >= menu.saturating_add(ART + 3) {
        (ART, 3)
    } else if height >= menu.saturating_add(ART + 1) {
        (ART, 1)
    } else {
        (0, 1)
    }
}

/// Draws the frame over `area`, scrolled to where the cursor is.
pub fn render(props: &Props, theme: &Theme, frame: &mut Frame, area: Rect) {
    let (art, hints) = heights(area.height, props.lines.len());
    let [art, body, hints] = Layout::vertical([
        Constraint::Length(art),
        Constraint::Fill(1),
        Constraint::Length(hints),
    ])
    .areas(area);
    if art.height > 0 {
        let logo = Paragraph::new(LOGO)
            .style(Style::new().fg(theme.logo))
            .alignment(Alignment::Center)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(theme.block_style())
                    .title("rrmj"),
            );
        frame.render_widget(logo, art);
    }
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(theme.block_style())
        .title(props.title.clone());
    let rows = usize::from(block.inner(body).height);
    let cursor = props
        .lines
        .iter()
        .position(|line| matches!(line, MenuLine::Item { selected: true, .. }));
    let offset = offset_showing(cursor.unwrap_or(0), props.lines.len(), rows);
    let lines: Vec<Line> = props
        .lines
        .iter()
        .skip(offset)
        .take(rows)
        .map(|l| line(l, theme))
        .collect();
    let menu = Paragraph::new(lines)
        .alignment(Alignment::Center)
        .block(block);
    frame.render_widget(menu, body);
    let hints_line = Hints::new(&props.hints, theme).line(Some(usize::from(hints.width)));
    frame.render_widget(
        Paragraph::new(hints_line).alignment(Alignment::Center),
        hints,
    );
}
