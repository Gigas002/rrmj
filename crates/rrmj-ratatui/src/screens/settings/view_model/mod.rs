//! The preferences as plain values, read from the screen's state; drawn by
//! [`super::view`].

use rrmj_i18n::t;
use std::path::Path;

use rrmj_app::text::{difficulty_label, label_cpu, label_response, label_turn, seat_name};
use rrmj_ratatui_ui::tokens::theme::Theme;

use super::{Field, SettingsScreen};
use crate::ui::input::{BindAction, Keybinds, format_chord};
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

/// A palette's name, by its id.
fn theme_label(id: &'static str) -> &'static str {
    match id {
        "default" => t!("theme-default"),
        "high-contrast" => t!("theme-high-contrast"),
        id => id,
    }
}

/// The screen's view of `screen`, naming `files` and `keys`' keys.
pub fn build(screen: &SettingsScreen, files: Files<'_>, keys: &Keybinds) -> SettingsVm {
    let prefs = screen.prefs();
    let mut lines = vec![
        FormLine::Text(t!(
            "settings-about",
            key = format_chord(keys.chord(BindAction::Back))
        )),
        FormLine::Blank,
    ];
    lines.extend(Field::ALL.iter().map(|field| {
        let (label, value) = match field {
            Field::Theme => (
                t!("settings-theme"),
                theme_label(Theme::named(&prefs.theme).id).to_string(),
            ),
            Field::RulesProfile => (
                t!("settings-rules"),
                prefs.rules_profile.as_str().to_string(),
            ),
            Field::DefaultDifficulty => (
                t!("settings-difficulty"),
                difficulty_label(prefs.default_difficulty).to_string(),
            ),
            Field::HumanSeat => (t!("settings-seat"), seat_name(prefs.human_seat).to_string()),
            Field::CpuStepDelay => (t!("field-cpu-delay"), label_cpu(prefs.cpu_step_delay_ms)),
            Field::TurnTimer => (t!("field-turn-timer"), label_turn(prefs.turn_timer_ms)),
            Field::ResponseTimer => (
                t!("field-response-timer"),
                label_response(prefs.response_timer_ms),
            ),
        };
        FormLine::Item {
            label: t!("settings-value", name = label, value = value),
            selected: screen.selected() == *field,
        }
    }));
    lines.push(FormLine::Blank);
    lines.push(FormLine::Text(match files.config {
        Some(path) => t!("settings-file", path = path.display().to_string()),
        None => t!("settings-no-file").into(),
    }));
    lines.push(FormLine::Text(t!(
        "settings-keybinds",
        path = files.keybinds.display().to_string()
    )));
    lines.push(FormLine::Text(t!(
        "settings-themes",
        themes = Theme::IDS.join(", ")
    )));
    SettingsVm {
        dialog: form_dialog::Props {
            title: t!("settings-title").into(),
            lines,
            hints: vec![
                key_hints::pair(
                    keys,
                    BindAction::MenuUp,
                    BindAction::MenuDown,
                    t!("hint-navigate"),
                ),
                key_hints::pair(
                    keys,
                    BindAction::MenuToggle,
                    BindAction::MenuCycle,
                    t!("hint-change"),
                ),
                key_hints::hint(keys, BindAction::Back, t!("hint-save-and-back")),
            ],
            width_pct: 80,
            height_pct: 75,
        },
    }
}
