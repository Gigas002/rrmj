//! The palettes and the styles built from them. Every widget takes its look from a
//! [`Theme`], so a palette changes in one place. Only the 16 basic colours, which every
//! terminal has.

use ratatui::style::{Color, Modifier, Style};

#[cfg(test)]
mod tests;

/// A palette: one colour per role.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Theme {
    /// Its name in the config (`default`, `high-contrast`).
    pub id: &'static str,
    /// Its name in the settings screen.
    pub label: &'static str,
    /// Body text and tiles.
    pub primary: Color,
    /// Titles and the selected menu entry.
    pub accent: Color,
    /// Borders.
    pub border: Color,
    /// The selected tile.
    pub selected: Color,
    /// Whose turn it is; the last discard.
    pub actor: Color,
    /// Riichi.
    pub riichi: Color,
    /// Dora.
    pub dora: Color,
    /// Danger (a discard that deals in).
    pub danger: Color,
    /// Safety (a safe discard).
    pub safe: Color,
    /// Text that matters less: hints, labels.
    pub muted: Color,
    /// Red fives.
    pub red_tile: Color,
    /// Scores and the status line.
    pub score: Color,
    /// The title art.
    pub logo: Color,
}

impl Default for Theme {
    fn default() -> Self {
        Self::dark()
    }
}

impl Theme {
    /// Every palette's id, in the order settings cycle through them.
    pub const IDS: [&'static str; 2] = ["default", "high-contrast"];

    /// The palette named `id`; the default for an unknown name.
    pub fn named(id: &str) -> Self {
        match id {
            "high-contrast" => Self::high_contrast(),
            _ => Self::dark(),
        }
    }

    /// The default palette, for a dark terminal.
    pub fn dark() -> Self {
        Self {
            id: "default",
            label: "Default (dark)",
            primary: Color::White,
            accent: Color::Green,
            border: Color::Cyan,
            selected: Color::Yellow,
            actor: Color::Green,
            riichi: Color::Magenta,
            dora: Color::LightRed,
            danger: Color::Red,
            safe: Color::Blue,
            muted: Color::DarkGray,
            red_tile: Color::Red,
            score: Color::Yellow,
            logo: Color::Yellow,
        }
    }

    /// Black and white, bold for emphasis: no meaning carried by hue alone.
    pub fn high_contrast() -> Self {
        Self {
            id: "high-contrast",
            label: "High contrast",
            primary: Color::White,
            accent: Color::White,
            border: Color::White,
            selected: Color::Black,
            actor: Color::White,
            riichi: Color::White,
            dora: Color::White,
            danger: Color::White,
            safe: Color::White,
            muted: Color::Gray,
            red_tile: Color::White,
            score: Color::White,
            logo: Color::White,
        }
    }

    /// Body text.
    pub fn text_style(&self) -> Style {
        Style::new().fg(self.primary)
    }

    /// Hints and labels.
    pub fn hint_style(&self) -> Style {
        Style::new().fg(self.muted)
    }

    /// Text pushed back further than hints.
    pub fn muted_style(&self) -> Style {
        Style::new().fg(self.muted).add_modifier(Modifier::DIM)
    }

    /// Whose turn it is; blinking while `pulsing`.
    pub fn actor_style(&self, pulsing: bool) -> Style {
        let style = Style::new().fg(self.actor).add_modifier(Modifier::BOLD);
        if pulsing {
            style.add_modifier(Modifier::RAPID_BLINK)
        } else {
            style
        }
    }

    /// Riichi; blinking slowly while `pulsing`.
    pub fn riichi_style(&self, pulsing: bool) -> Style {
        let style = Style::new().fg(self.riichi).add_modifier(Modifier::BOLD);
        if pulsing {
            style.add_modifier(Modifier::SLOW_BLINK)
        } else {
            style
        }
    }

    /// Borders of panels and dialogs.
    pub fn block_style(&self) -> Style {
        Style::new().fg(self.border)
    }

    /// Titles.
    pub fn title_style(&self) -> Style {
        Style::new().fg(self.accent).add_modifier(Modifier::BOLD)
    }

    /// The selected entry of a menu or form.
    pub fn menu_selected_style(&self) -> Style {
        Style::new().fg(self.accent).add_modifier(Modifier::BOLD)
    }

    /// Scores and the status line.
    pub fn status_style(&self) -> Style {
        Style::new().fg(self.score)
    }

    /// Dora.
    pub fn dora_style(&self) -> Style {
        Style::new().fg(self.dora)
    }
}
