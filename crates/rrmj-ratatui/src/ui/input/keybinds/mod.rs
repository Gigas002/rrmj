use std::collections::HashMap;
use std::fs;
use std::path::Path;

use ratatui::crossterm::event::{KeyCode, KeyModifiers};

use rrmj_i18n::t;

use crate::error::AppError;
use crate::ui::input::key::{BindAction, KeyChord, parse_key_spec};

#[cfg(test)]
mod tests;

/// An action's entry in the keybinds file, and what it is called.
#[derive(Debug, Clone, Copy)]
pub struct Binding {
    /// What the key does.
    pub action: BindAction,
    /// Its section in the file.
    pub section: &'static str,
    /// Its name in the section.
    pub name: &'static str,
    /// The key bound to it when the file doesn't say.
    default: &'static str,
    /// What the help calls it.
    pub label: fn() -> &'static str,
}

/// Every action a key can be bound to, section by section.
pub const BINDINGS: &[Binding] = &[
    Binding {
        action: BindAction::Quit,
        section: "global",
        name: "quit",
        default: "q",
        label: || t!("key-quit"),
    },
    Binding {
        action: BindAction::Help,
        section: "global",
        name: "help",
        default: "h",
        label: || t!("key-help"),
    },
    Binding {
        action: BindAction::Back,
        section: "global",
        name: "back",
        default: "esc",
        label: || t!("key-back"),
    },
    Binding {
        action: BindAction::MainMenu,
        section: "global",
        name: "main_menu",
        default: "m",
        label: || t!("key-main-menu"),
    },
    Binding {
        action: BindAction::MenuUp,
        section: "menu",
        name: "up",
        default: "up",
        label: || t!("key-menu-up"),
    },
    Binding {
        action: BindAction::MenuDown,
        section: "menu",
        name: "down",
        default: "down",
        label: || t!("key-menu-down"),
    },
    Binding {
        action: BindAction::MenuSelect,
        section: "menu",
        name: "select",
        default: "enter",
        label: || t!("key-menu-select"),
    },
    Binding {
        action: BindAction::MenuToggle,
        section: "menu",
        name: "toggle",
        default: "space",
        label: || t!("key-menu-toggle"),
    },
    Binding {
        action: BindAction::MenuCycle,
        section: "menu",
        name: "cycle",
        default: "tab",
        label: || t!("key-menu-cycle"),
    },
    Binding {
        action: BindAction::Pass,
        section: "table",
        name: "pass",
        default: "p",
        label: || t!("key-pass"),
    },
    Binding {
        action: BindAction::Ron,
        section: "table",
        name: "ron",
        default: "r",
        label: || t!("key-ron"),
    },
    Binding {
        action: BindAction::Pon,
        section: "table",
        name: "pon",
        default: "o",
        label: || t!("key-pon"),
    },
    Binding {
        action: BindAction::Chi,
        section: "table",
        name: "chi",
        default: "c",
        label: || t!("key-chi"),
    },
    Binding {
        action: BindAction::OpenKan,
        section: "table",
        name: "open_kan",
        default: "k",
        label: || t!("key-open-kan"),
    },
    Binding {
        action: BindAction::Kakan,
        section: "table",
        name: "kakan",
        default: "u",
        label: || t!("key-kakan"),
    },
    Binding {
        action: BindAction::ClosedKan,
        section: "table",
        name: "closed_kan",
        default: "g",
        label: || t!("key-closed-kan"),
    },
    Binding {
        action: BindAction::Tsumo,
        section: "table",
        name: "tsumo",
        default: "t",
        label: || t!("key-tsumo"),
    },
    Binding {
        action: BindAction::Riichi,
        section: "table",
        name: "riichi",
        default: "i",
        label: || t!("key-riichi"),
    },
    Binding {
        action: BindAction::AbortNineTerminals,
        section: "table",
        name: "abort_nine_terminals",
        default: "a",
        label: || t!("key-abort"),
    },
    Binding {
        action: BindAction::Discard,
        section: "table",
        name: "discard",
        default: "d",
        label: || t!("key-discard"),
    },
    Binding {
        action: BindAction::TilePrev,
        section: "table",
        name: "tile_prev",
        default: "left",
        label: || t!("key-tile-previous"),
    },
    Binding {
        action: BindAction::TileNext,
        section: "table",
        name: "tile_next",
        default: "right",
        label: || t!("key-tile-next"),
    },
    Binding {
        action: BindAction::Confirm,
        section: "table",
        name: "confirm",
        default: "enter",
        label: || t!("key-confirm"),
    },
    Binding {
        action: BindAction::Continue,
        section: "overlay",
        name: "continue",
        default: "enter",
        label: || t!("key-continue"),
    },
    Binding {
        action: BindAction::RulesReference,
        section: "overlay",
        name: "rules",
        default: "?",
        label: || t!("key-rules"),
    },
    Binding {
        action: BindAction::Scores,
        section: "overlay",
        name: "scores",
        default: "s",
        label: || t!("key-scores"),
    },
    Binding {
        action: BindAction::Recommendations,
        section: "overlay",
        name: "recommendations",
        default: "e",
        label: || t!("key-recommendations"),
    },
    Binding {
        action: BindAction::RulesAlternate,
        section: "overlay",
        name: "rules_alternate",
        default: "y",
        label: || t!("key-rules-alternate"),
    },
    Binding {
        action: BindAction::ScrollUp,
        section: "overlay",
        name: "scroll_up",
        default: "up",
        label: || t!("key-scroll-up"),
    },
    Binding {
        action: BindAction::ScrollDown,
        section: "overlay",
        name: "scroll_down",
        default: "down",
        label: || t!("key-scroll-down"),
    },
    Binding {
        action: BindAction::PageUp,
        section: "overlay",
        name: "page_up",
        default: "pageup",
        label: || t!("key-page-up"),
    },
    Binding {
        action: BindAction::PageDown,
        section: "overlay",
        name: "page_down",
        default: "pagedown",
        label: || t!("key-page-down"),
    },
    Binding {
        action: BindAction::PlayPause,
        section: "replay",
        name: "play_pause",
        default: "space",
        label: || t!("key-play-pause"),
    },
    Binding {
        action: BindAction::ReplayStart,
        section: "replay",
        name: "start",
        default: "home",
        label: || t!("key-replay-start"),
    },
    Binding {
        action: BindAction::ReplayEnd,
        section: "replay",
        name: "end",
        default: "end",
        label: || t!("key-replay-end"),
    },
    Binding {
        action: BindAction::NextHand,
        section: "replay",
        name: "next_hand",
        default: "n",
        label: || t!("key-next-hand"),
    },
    Binding {
        action: BindAction::PreviousHand,
        section: "replay",
        name: "previous_hand",
        default: "b",
        label: || t!("key-previous-hand"),
    },
    Binding {
        action: BindAction::ViewSeat(0),
        section: "replay",
        name: "view_seat_1",
        default: "1",
        label: || t!("key-view-seat-1"),
    },
    Binding {
        action: BindAction::ViewSeat(1),
        section: "replay",
        name: "view_seat_2",
        default: "2",
        label: || t!("key-view-seat-2"),
    },
    Binding {
        action: BindAction::ViewSeat(2),
        section: "replay",
        name: "view_seat_3",
        default: "3",
        label: || t!("key-view-seat-3"),
    },
    Binding {
        action: BindAction::ViewSeat(3),
        section: "replay",
        name: "view_seat_4",
        default: "4",
        label: || t!("key-view-seat-4"),
    },
    Binding {
        action: BindAction::FilterScenarios,
        section: "scenarios",
        name: "filter",
        default: "f",
        label: || t!("key-filter"),
    },
    Binding {
        action: BindAction::ImportScenario,
        section: "scenarios",
        name: "import",
        default: "i",
        label: || t!("key-import"),
    },
];

/// The key bound to each action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keybinds {
    bindings: HashMap<BindAction, KeyChord>,
}

impl Keybinds {
    /// The keybinds in `path`, or the built-in ones when there is no file there and
    /// `required` is false (the default location rather than a path the player named).
    ///
    /// # Errors
    ///
    /// [`AppError::Read`] when the file can't be read, or is missing and `required`;
    /// [`AppError::Keybinds`] when it names an unknown section, action or key.
    pub fn load(path: &Path, required: bool) -> Result<Self, AppError> {
        match fs::read_to_string(path) {
            Ok(text) => Self::parse(&text, path),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && !required => {
                Ok(Self::default_map())
            }
            Err(source) => Err(AppError::Read {
                path: path.to_path_buf(),
                source,
            }),
        }
    }

    /// The built-in keybinds.
    pub fn default_map() -> Self {
        let bindings = BINDINGS.iter().map(|binding| {
            let chord = parse_key_spec(binding.default).expect("built-in key spec is valid");
            (binding.action, chord)
        });
        Self {
            bindings: bindings.collect(),
        }
    }

    /// Parses the text of the keybinds file at `path` (named in errors).
    ///
    /// # Errors
    ///
    /// [`AppError::Keybinds`], naming the line, section, action or key that is wrong.
    pub fn parse(text: &str, path: &Path) -> Result<Self, AppError> {
        let table: toml::Table = toml::from_str(text).map_err(|err| AppError::Keybinds {
            path: path.to_path_buf(),
            detail: crate::config::toml_detail(text, &err),
        })?;

        // What the file leaves out keeps its built-in key.
        let mut keybinds = Self::default_map();
        for (section, value) in &table {
            let Some(section_table) = value.as_table() else {
                return Err(AppError::Keybinds {
                    path: path.to_path_buf(),
                    detail: format!("section [{section}] must be a table"),
                });
            };
            for (name, value) in section_table {
                let action = parse_action_name(section, name, path)?;
                let Some(spec) = value.as_str() else {
                    return Err(AppError::Keybinds {
                        path: path.to_path_buf(),
                        detail: format!("[{section}] {name} must be a string"),
                    });
                };
                let chord = parse_key_spec(spec).map_err(|detail| AppError::Keybinds {
                    path: path.to_path_buf(),
                    detail: format!("[{section}] {name}: {detail}"),
                })?;
                keybinds.bindings.insert(action, chord);
            }
        }

        Ok(keybinds)
    }

    /// The key bound to `action`.
    pub fn chord(&self, action: BindAction) -> KeyChord {
        self.bindings
            .get(&action)
            .copied()
            .expect("every action has a binding")
    }

    /// Whether `key` is the one bound to `action`: a forward lookup, so a key several
    /// actions share answers for each of them.
    pub fn pressed(&self, key: KeyChord, action: BindAction) -> bool {
        self.chord(action).normalized() == key.normalized()
    }

    /// How many lines `key` scrolls a text by, `page` for the page keys; none for any
    /// other key.
    pub fn scrolls(&self, key: KeyChord, page: usize) -> isize {
        let page = page.cast_signed();
        [
            (BindAction::ScrollUp, -1),
            (BindAction::ScrollDown, 1),
            (BindAction::PageUp, -page),
            (BindAction::PageDown, page),
        ]
        .into_iter()
        .find(|(action, _)| self.pressed(key, *action))
        .map_or(0, |(_, lines)| lines)
    }

    /// Whether `key` selects, confirms or continues: what Enter does by default.
    pub fn activates(&self, key: KeyChord) -> bool {
        [
            BindAction::MenuSelect,
            BindAction::Confirm,
            BindAction::Continue,
        ]
        .into_iter()
        .any(|action| self.pressed(key, action))
    }
}

fn parse_action_name(section: &str, name: &str, path: &Path) -> Result<BindAction, AppError> {
    BINDINGS
        .iter()
        .find(|binding| binding.section == section && binding.name == name)
        .map(|binding| binding.action)
        .ok_or_else(|| AppError::Keybinds {
            path: path.to_path_buf(),
            detail: format!("unknown action '{section}.{name}'"),
        })
}

/// What a key is called on the screen: `Ctrl+Space`.
pub fn format_chord(chord: KeyChord) -> String {
    let mut parts = Vec::new();
    if chord.modifiers.contains(KeyModifiers::CONTROL) {
        parts.push("Ctrl");
    }
    if chord.modifiers.contains(KeyModifiers::ALT) {
        parts.push("Alt");
    }
    if chord.modifiers.contains(KeyModifiers::SHIFT) {
        parts.push("Shift");
    }
    let key = chord_label(chord.code);
    parts.push(key.as_str());
    parts.join("+")
}

fn chord_label(code: KeyCode) -> String {
    match code {
        KeyCode::Char(' ') => "Space".into(),
        KeyCode::Char(c) => c.to_string(),
        KeyCode::Enter => "Enter".into(),
        KeyCode::Esc => "Esc".into(),
        KeyCode::Backspace => "Backspace".into(),
        KeyCode::Tab => "Tab".into(),
        KeyCode::Up => "Up".into(),
        KeyCode::Down => "Down".into(),
        KeyCode::Left => "Left".into(),
        KeyCode::Right => "Right".into(),
        KeyCode::PageUp => "PageUp".into(),
        KeyCode::PageDown => "PageDown".into(),
        KeyCode::Home => "Home".into(),
        KeyCode::End => "End".into(),
        other => format!("{other:?}"),
    }
}
