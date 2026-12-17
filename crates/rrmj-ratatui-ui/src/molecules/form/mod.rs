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
    fields
        .iter()
        .map(|field| field.line(theme))
        .chain(std::iter::once(confirm_line(
            confirm,
            confirm_selected,
            theme,
        )))
        .collect()
}

/// The confirm entry alone (`> Start match`), bold while `selected`: for a form whose
/// fields are not all [`Field`]s.
pub fn confirm_line(confirm: &str, selected: bool, theme: &Theme) -> Line<'static> {
    let style = if selected {
        theme.status_style().add_modifier(Modifier::BOLD)
    } else {
        theme.text_style()
    };
    Line::from(Span::styled(format!("> {confirm}"), style))
}
