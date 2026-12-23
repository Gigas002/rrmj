//! The help as plain values, read from its state and the bindings; drawn by
//! [`super::view`].

use super::{Context, Help};
use crate::ui::input::{BINDINGS, BindAction, Binding, Keybinds, format_chord};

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
}

fn line(keys: &Keybinds, binding: &Binding) -> HelpLine {
    let key = format_chord(keys.chord(binding.action));
    HelpLine::Text(format!("{:28} {key}", binding.label))
}

fn section(lines: &mut Vec<HelpLine>, heading: &str) {
    lines.push(HelpLine::Blank);
    lines.push(HelpLine::Heading(heading.into()));
}

/// The help's view of `help`, from `keys`' bindings.
pub fn build(help: &Help, keys: &Keybinds) -> HelpVm {
    let text = |s: &str| HelpLine::Text(s.into());
    let mut lines = vec![
        HelpLine::Text(format!(
            "Keybind help — press {} or {} to close",
            format_chord(keys.chord(BindAction::Help)),
            format_chord(keys.chord(BindAction::Back))
        )),
        HelpLine::Blank,
    ];
    lines.extend(BINDINGS.iter().map(|b| line(keys, b)));
    let binding = |action| {
        let of_action = BINDINGS.iter().find(|b| b.action == action);
        of_action.map_or(HelpLine::Blank, |b| line(keys, b))
    };
    match help.context() {
        Context::Menu => {}
        Context::Table => {
            section(&mut lines, "At the table");
            lines.push(binding(BindAction::Back));
            lines.push(text(
                "  Pause menu: resume, save game, return to main menu, quit",
            ));
            lines.push(binding(BindAction::MainMenu));
            lines.push(text(
                "  Return to main menu without saving (use pause menu to save)",
            ));
        }
        Context::Scenarios => {
            section(&mut lines, "Scenarios (community packs)");
            lines.push(text("  f — cycle tag filter  i — import JSON from path"));
        }
        #[cfg(feature = "debug-menu")]
        Context::DebugScenarios => {
            section(&mut lines, "Debug scenarios (repo CI fixtures)");
            lines.push(text("  examples/scenarios/*.json — f filter  i import"));
        }
        Context::Replay => {
            section(&mut lines, "Replay (observe only)");
            for action in [
                BindAction::Back,
                BindAction::TilePrev,
                BindAction::TileNext,
                BindAction::MenuCycle,
            ] {
                lines.push(binding(action));
            }
            lines.extend([
                text("  Space — play / pause auto-step"),
                text("  Home / End — jump to start / end"),
                text("  n / b — next / previous hand"),
                text("  1-4 — view seat (full hand)"),
            ]);
        }
    }
    HelpVm { lines }
}
