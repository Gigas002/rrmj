//! The preferences as plain values, read from the screen's state; drawn by
//! [`super::view`].

use std::path::Path;

use rrmj_app::text::{difficulty_label, label_cpu, label_response, label_turn, seat_name};
use rrmj_ratatui_ui::tokens::theme::Theme;

use super::{Field, SettingsScreen};
use crate::ui::input::{BindAction, Keybinds};
use crate::widgets::form_dialog::{self, FormLine};
use crate::widgets::key_hints;

#[cfg(test)]
mod tests;

/// Where the preferences go and where the keys come from.
#[derive(Debug, Clone, Copy)]
pub struct Files<'a> {
    /// The config file written on Esc; none with `--no-config`.
    pub config: Option<&'a Path>,
    /// The keybinds file read at start.
    pub keybinds: &'a Path,
}

/// What the screen shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsVm {
    /// The dialog: the preferences, the files, the hints.
    pub dialog: form_dialog::Props,
}

/// The screen's view of `screen`, naming `files` and `keys`' keys.
pub fn build(screen: &SettingsScreen, files: Files<'_>, keys: &Keybinds) -> SettingsVm {
    let prefs = screen.prefs();
    let mut lines = vec![
        FormLine::Text("Settings — changes saved when you press Esc".into()),
        FormLine::Blank,
    ];
    lines.extend(Field::ALL.iter().map(|field| {
        let (label, value) = match field {
            Field::Theme => ("Theme", Theme::named(&prefs.theme).label.to_string()),
            Field::RulesProfile => ("Rules profile", prefs.rules_profile.as_str().to_string()),
            Field::DefaultDifficulty => (
                "Default CPU difficulty",
                difficulty_label(prefs.default_difficulty).to_string(),
            ),
            Field::HumanSeat => (
                "Preferred human seat",
                seat_name(prefs.human_seat).to_string(),
            ),
            Field::CpuStepDelay => ("CPU decision delay", label_cpu(prefs.cpu_step_delay_ms)),
            Field::TurnTimer => ("Turn timer", label_turn(prefs.turn_timer_ms)),
            Field::ResponseTimer => (
                "Call response timer",
                label_response(prefs.response_timer_ms),
            ),
        };
        FormLine::Item {
            label: format!("{label}: {value}"),
            selected: screen.selected() == *field,
        }
    }));
    lines.push(FormLine::Blank);
    lines.push(FormLine::Text(match files.config {
        Some(path) => format!("Config file: {}", path.display()),
        None => "Config file: none (--no-config): changes last until you quit".into(),
    }));
    lines.push(FormLine::Text(format!(
        "Keybinds: {}",
        files.keybinds.display()
    )));
    lines.push(FormLine::Text(format!(
        "Built-in themes: {}",
        Theme::IDS.join(", ")
    )));
    SettingsVm {
        dialog: form_dialog::Props {
            title: "Settings".into(),
            lines,
            hints: vec![
                key_hints::pair(keys, BindAction::MenuUp, BindAction::MenuDown, "navigate"),
                key_hints::pair(
                    keys,
                    BindAction::MenuToggle,
                    BindAction::MenuCycle,
                    "change",
                ),
                key_hints::hint(keys, BindAction::Back, "save & back"),
            ],
            width_pct: 80,
            height_pct: 75,
        },
    }
}
