//! The help as plain values, read from its state and the bindings; drawn by
//! [`super::view`].

use rrmj_i18n::t;
use rrmj_ratatui_ui::atoms::hint::Hint;

use super::{Context, Help};
use crate::ui::input::{BINDINGS, BindAction, Keybinds, format_chord};
use crate::widgets::key_hints;

#[cfg(test)]
mod tests;

/// A line of the help.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HelpLine {
    /// Plain text.
    Text(String),
    /// A section's heading, muted.
    Heading(String),
    /// An empty line.
    Blank,
}

/// What the help shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelpVm {
    /// Its lines.
    pub lines: Vec<HelpLine>,
    /// The first line shown.
    pub scroll: usize,
    /// How to scroll and close it.
    pub hints: Vec<Hint>,
}

/// A text, asked for when it is shown.
type Text = fn() -> &'static str;

/// The sections of the keybinds file, and what each is called.
const SECTIONS: [(&str, Text); 6] = [
    ("table", || t!("help-table")),
    ("replay", || t!("help-replay")),
    ("scenarios", || t!("help-scenarios")),
    ("menu", || t!("help-menu")),
    ("global", || t!("help-global")),
    ("overlay", || t!("help-overlay")),
];

/// The section of the screen under the help.
fn own_section(context: Context) -> &'static str {
    match context {
        Context::Menu => "menu",
        Context::Scenarios => "scenarios",
        #[cfg(feature = "debug-menu")]
        Context::DebugScenarios => "scenarios",
        Context::Table => "table",
        Context::Replay => "replay",
    }
}

/// How many lines the help has.
pub fn line_count() -> usize {
    BINDINGS.len() + 2 * SECTIONS.len() - 1
}

/// The help's view of `help`, from `keys`' bindings: the keys of the screen under it
/// first.
pub fn build(help: &Help, keys: &Keybinds) -> HelpVm {
    let own = own_section(help.context());
    let mut sections = SECTIONS;
    sections.sort_by_key(|(section, _)| *section != own);
    let mut lines = Vec::new();
    for (section, heading) in sections {
        if !lines.is_empty() {
            lines.push(HelpLine::Blank);
        }
        lines.push(HelpLine::Heading(heading().into()));
        let of_section = BINDINGS.iter().filter(|b| b.section == section);
        lines.extend(of_section.map(|binding| {
            let key = format_chord(keys.chord(binding.action));
            HelpLine::Text(format!("{:28} {key}", (binding.label)()))
        }));
    }
    HelpVm {
        lines,
        scroll: help.scroll(),
        hints: vec![
            key_hints::pair(
                keys,
                BindAction::ScrollUp,
                BindAction::ScrollDown,
                t!("hint-scroll"),
            ),
            key_hints::pair(
                keys,
                BindAction::PageUp,
                BindAction::PageDown,
                t!("hint-page"),
            ),
            key_hints::pair(keys, BindAction::Help, BindAction::Back, t!("hint-close")),
        ],
    }
}
