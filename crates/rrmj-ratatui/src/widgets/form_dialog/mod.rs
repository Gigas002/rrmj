//! A form in a dialog over the screen behind: lines of text, fields and seats, a confirm
//! entry, and the key hints at the bottom.
//!
//! ```text
//! ┌ Load game — choose seat ────────────┐
//! │ Save: East 2 · 1 honba              │
//! │ Your seat: South (recommended)      │
//! │ > Load game                         │
//! │                                     │
//! │ Up/Down navigate  Space/Tab change  │
//! └─────────────────────────────────────┘
//! ```

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use rrmj_ratatui_ui::atoms::field::Field;
use rrmj_ratatui_ui::atoms::hint::Hint;
use rrmj_ratatui_ui::atoms::menu_item::MenuItem;
use rrmj_ratatui_ui::atoms::text_input::TextInput;
use rrmj_ratatui_ui::molecules::dialog::{Dialog, centered_percent};
use rrmj_ratatui_ui::molecules::form::confirm_line;
use rrmj_ratatui_ui::molecules::hints::Hints;
use rrmj_ratatui_ui::tokens::theme::Theme;

use crate::widgets::seat_row;

#[cfg(test)]
mod tests;

/// One line of the form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormLine {
    /// Plain text.
    Text(String),
    /// Text in the hint tone.
    Hint(String),
    /// A label and a value in the status tone, bold: `Originally played as: South`.
    Fact {
        /// What it is.
        label: String,
        /// What it says.
        value: String,
    },
    /// A setting whose value is highlighted while selected.
    Field(Field),
    /// A setting shown as a whole menu entry: `> Theme: Default`.
    Item {
        /// What it says.
        label: String,
        /// Whether the cursor is on it.
        selected: bool,
    },
    /// A seat of the new-game form.
    Seat(seat_row::Props),
    /// The confirm entry: `> Start match`.
    Confirm {
        /// What it says.
        label: String,
        /// Whether the cursor is on it.
        selected: bool,
    },
    /// A text being typed, with its cursor.
    Input(TextInput),
    /// An empty line.
    Blank,
}

/// What the dialog shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// Its title.
    pub title: String,
    /// Its lines.
    pub lines: Vec<FormLine>,
    /// The hints under them.
    pub hints: Vec<Hint>,
    /// Its width, in percent of the screen.
    pub width_pct: u16,
    /// Its height, in percent of the screen.
    pub height_pct: u16,
}

/// The line `line` is drawn as.
pub fn line(line: &FormLine, theme: &Theme) -> Line<'static> {
    match line {
        FormLine::Text(text) => Line::from(text.clone()),
        FormLine::Hint(text) => Line::from(Span::styled(text.clone(), theme.hint_style())),
        FormLine::Fact { label, value } => Line::from(vec![
            Span::raw(format!("{label}: ")),
            Span::styled(
                value.clone(),
                theme.status_style().add_modifier(Modifier::BOLD),
            ),
        ]),
        FormLine::Field(field) => field.line(theme),
        FormLine::Item { label, selected } => MenuItem::new(label.clone(), *selected).line(theme),
        FormLine::Seat(seat) => seat_row::line(seat, theme),
        FormLine::Confirm { label, selected } => confirm_line(label, *selected, theme),
        FormLine::Input(input) => input.line(theme),
        FormLine::Blank => Line::from(""),
    }
}

/// Draws the dialog in the middle of `area`, over what is there.
pub fn render(props: &Props, theme: &Theme, frame: &mut Frame, area: Rect) {
    let rect = centered_percent(props.width_pct, props.height_pct, area);
    let mut lines: Vec<Line> = props.lines.iter().map(|l| line(l, theme)).collect();
    if !props.hints.is_empty() {
        lines.push(Line::from(""));
        let inner = usize::from(rect.width.saturating_sub(2));
        lines.push(Hints::new(&props.hints, theme).line(Some(inner)));
    }
    frame.render_widget(Dialog::new(props.title.clone(), lines, theme), rect);
}
