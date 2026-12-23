//! A form: [`crate::atoms::field`] atoms one per line, then a confirm entry: the settings
//! of a new match, of a resumed one.

use ratatui::style::Modifier;
use ratatui::text::{Line, Span};

use crate::atoms::menu_item::cursor;
use crate::tokens::theme::Theme;

#[cfg(test)]
mod tests;

/// The confirm entry, `> Start match` while `selected`: bold, unlike a field.
pub fn confirm_line(confirm: &str, selected: bool, theme: &Theme) -> Line<'static> {
    let style = if selected {
        theme.status_style().add_modifier(Modifier::BOLD)
    } else {
        theme.text_style()
    };
    Line::from(Span::styled(
        format!("{}{confirm}", cursor(selected)),
        style,
    ))
}
