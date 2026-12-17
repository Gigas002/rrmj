//! A form: [`Field`] atoms one per line, then a confirm entry: the settings of a new
//! match, of a resumed one.

use ratatui::style::Modifier;
use ratatui::text::{Line, Span};

use crate::atoms::field::Field;
use crate::tokens::theme::Theme;

#[cfg(test)]
mod tests;

/// The lines of a form: its fields, then `confirm` (`> Start match`), bold while
/// `confirm_selected`.
pub fn lines(
    fields: &[Field],
    confirm: &str,
    confirm_selected: bool,
    theme: &Theme,
) -> Vec<Line<'static>> {
    let confirm_style = if confirm_selected {
        theme.status_style().add_modifier(Modifier::BOLD)
    } else {
        theme.text_style()
    };
    fields
        .iter()
        .map(|field| field.line(theme))
        .chain(std::iter::once(Line::from(Span::styled(
            format!("> {confirm}"),
            confirm_style,
        ))))
        .collect()
}
