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
use rrmj_ratatui_ui::tokens::theme::Theme;

use crate::ui::input::{BindAction, Keybinds, format_chord};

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

/// The hint for `action`'s key: `Enter select`.
pub fn hint(keys: &Keybinds, action: BindAction, label: &str) -> Hint {
    Hint::new(format_chord(keys.chord(action)), label)
}

/// The hints every menu has: move, select, help, rules.
pub fn menu_hints(keys: &Keybinds) -> Vec<Hint> {
    vec![
        Hint::new(
            format!(
                "{}/{}",
                format_chord(keys.chord(BindAction::MenuUp)),
                format_chord(keys.chord(BindAction::MenuDown))
            ),
            "navigate",
        ),
        hint(keys, BindAction::MenuSelect, "select"),
        hint(keys, BindAction::Help, "help"),
        hint(keys, BindAction::RulesReference, "rules"),
    ]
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

/// Draws the frame over `area`.
pub fn render(props: &Props, theme: &Theme, frame: &mut Frame, area: Rect) {
    let [art, body, hints] = Layout::vertical([
        Constraint::Length(8),
        Constraint::Min(6),
        Constraint::Length(3),
    ])
    .areas(area);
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
    let lines: Vec<Line> = props.lines.iter().map(|l| line(l, theme)).collect();
    let menu = Paragraph::new(lines).alignment(Alignment::Center).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(theme.block_style())
            .title(props.title.clone()),
    );
    frame.render_widget(menu, body);
    let hints_line = Hints::new(&props.hints, theme).line(Some(usize::from(hints.width)));
    frame.render_widget(
        Paragraph::new(hints_line).alignment(Alignment::Center),
        hints,
    );
}
