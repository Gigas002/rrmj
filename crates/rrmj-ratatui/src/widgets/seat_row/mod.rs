//! A seat in the new-game form: `East: [Human]  (Medium)`, who plays it and how well, each
//! highlighted while selected.

use ratatui::text::{Line, Span};
use rrmj_core::agent::PlayerSlot;
use rrmj_core::ai::Difficulty;
use rrmj_ratatui_ui::tokens::theme::Theme;

#[cfg(test)]
mod tests;

/// What the row shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// The seat's wind.
    pub seat: String,
    /// Who plays it: `Human`, `CPU`.
    pub slot: String,
    /// The CPU's difficulty.
    pub difficulty: String,
    /// Whether the cursor is on the player.
    pub slot_selected: bool,
    /// Whether the cursor is on the difficulty.
    pub difficulty_selected: bool,
}

/// The row of `seat`, played by `slot` at `difficulty`.
pub fn props(
    seat: usize,
    slot: PlayerSlot,
    difficulty: Difficulty,
    slot_selected: bool,
    difficulty_selected: bool,
) -> Props {
    let slot = match slot {
        PlayerSlot::Human => "Human",
        PlayerSlot::Cpu => "CPU",
        PlayerSlot::Remote => "Remote",
    };
    Props {
        seat: rrmj_app::text::seat_name(seat).into(),
        slot: slot.into(),
        difficulty: rrmj_app::text::difficulty_label(difficulty).into(),
        slot_selected,
        difficulty_selected,
    }
}

/// The row as a line.
pub fn line(props: &Props, theme: &Theme) -> Line<'static> {
    let style = |selected: bool| {
        if selected {
            theme.menu_selected_style()
        } else {
            theme.text_style()
        }
    };
    Line::from(vec![
        Span::raw(format!("{}: ", props.seat)),
        Span::styled(format!("[{}]", props.slot), style(props.slot_selected)),
        Span::raw("  "),
        Span::styled(
            format!("({})", props.difficulty),
            style(props.difficulty_selected),
        ),
    ])
}
