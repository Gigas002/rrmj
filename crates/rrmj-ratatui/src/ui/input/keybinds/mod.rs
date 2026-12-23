use std::collections::HashMap;
use std::fs;
use std::path::Path;

use ratatui::crossterm::event::{KeyCode, KeyModifiers};

use crate::error::AppError;
use crate::ui::input::key::{BindAction, KeyChord, parse_key_spec};

#[cfg(test)]
mod tests;

/// An action's entry in the keybinds file, and what it is called.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    pub label: &'static str,
}

/// Every action a key can be bound to, section by section.
pub const BINDINGS: &[Binding] = &[
    Binding {
        action: BindAction::Quit,
        section: "global",
        name: "quit",
        default: "q",
        label: "Quit",
    },
    Binding {
        action: BindAction::Help,
        section: "global",
        name: "help",
        default: "h",
        label: "Keybind help",
    },
    Binding {
        action: BindAction::Back,
        section: "global",
        name: "back",
        default: "esc",
        label: "Back / cancel",
    },
    Binding {
        action: BindAction::MainMenu,
        section: "global",
        name: "main_menu",
        default: "m",
        label: "Return to main menu (table)",
    },
    Binding {
        action: BindAction::MenuUp,
        section: "menu",
        name: "up",
        default: "up",
        label: "Menu up",
    },
    Binding {
        action: BindAction::MenuDown,
        section: "menu",
        name: "down",
        default: "down",
        label: "Menu down",
    },
    Binding {
        action: BindAction::MenuSelect,
        section: "menu",
        name: "select",
        default: "enter",
        label: "Select",
    },
    Binding {
        action: BindAction::MenuToggle,
        section: "menu",
        name: "toggle",
        default: "space",
        label: "Change value",
    },
    Binding {
        action: BindAction::MenuCycle,
        section: "menu",
        name: "cycle",
        default: "tab",
        label: "Change value / next seat",
    },
    Binding {
        action: BindAction::Pass,
        section: "table",
        name: "pass",
        default: "p",
        label: "Pass",
    },
    Binding {
        action: BindAction::Ron,
        section: "table",
        name: "ron",
        default: "r",
        label: "Ron",
    },
    Binding {
        action: BindAction::Pon,
        section: "table",
        name: "pon",
        default: "o",
        label: "Pon",
    },
    Binding {
        action: BindAction::Chi,
        section: "table",
        name: "chi",
        default: "c",
        label: "Chi",
    },
    Binding {
        action: BindAction::OpenKan,
        section: "table",
        name: "open_kan",
        default: "k",
        label: "Open kan",
    },
    Binding {
        action: BindAction::Kakan,
        section: "table",
        name: "kakan",
        default: "u",
        label: "Added kan (kakan)",
    },
    Binding {
        action: BindAction::ClosedKan,
        section: "table",
        name: "closed_kan",
        default: "g",
        label: "Closed kan",
    },
    Binding {
        action: BindAction::Tsumo,
        section: "table",
        name: "tsumo",
        default: "t",
        label: "Tsumo",
    },
    Binding {
        action: BindAction::Riichi,
        section: "table",
        name: "riichi",
        default: "i",
        label: "Riichi",
    },
    Binding {
        action: BindAction::AbortNineTerminals,
        section: "table",
        name: "abort_nine_terminals",
        default: "a",
        label: "Abort (nine terminals)",
    },
    Binding {
        action: BindAction::Discard,
        section: "table",
        name: "discard",
        default: "d",
        label: "Discard",
    },
    Binding {
        action: BindAction::TilePrev,
        section: "table",
        name: "tile_prev",
        default: "left",
        label: "Previous tile",
    },
    Binding {
        action: BindAction::TileNext,
        section: "table",
        name: "tile_next",
        default: "right",
        label: "Next tile",
    },
    Binding {
        action: BindAction::Confirm,
        section: "table",
        name: "confirm",
        default: "enter",
        label: "Confirm",
    },
    Binding {
        action: BindAction::Continue,
        section: "overlay",
        name: "continue",
        default: "enter",
        label: "Continue",
    },
    Binding {
        action: BindAction::RulesReference,
        section: "overlay",
        name: "rules",
        default: "?",
        label: "Rules / yaku reference",
    },
    Binding {
        action: BindAction::Scores,
        section: "overlay",
        name: "scores",
        default: "s",
        label: "Scores",
    },
    Binding {
        action: BindAction::Recommendations,
        section: "overlay",
        name: "recommendations",
        default: "e",
        label: "Win path recommendations",
    },
    Binding {
        action: BindAction::RulesAlternate,
        section: "overlay",
        name: "rules_alternate",
        default: "y",
        label: "Rules, second key",
    },
    Binding {
        action: BindAction::ScrollUp,
        section: "overlay",
        name: "scroll_up",
        default: "up",
        label: "Scroll up",
    },
    Binding {
        action: BindAction::ScrollDown,
        section: "overlay",
        name: "scroll_down",
        default: "down",
        label: "Scroll down",
    },
    Binding {
        action: BindAction::PageUp,
        section: "overlay",
        name: "page_up",
        default: "pageup",
        label: "Scroll a page up",
    },
    Binding {
        action: BindAction::PageDown,
        section: "overlay",
        name: "page_down",
        default: "pagedown",
        label: "Scroll a page down",
    },
    Binding {
        action: BindAction::PlayPause,
        section: "replay",
        name: "play_pause",
        default: "space",
        label: "Play / pause",
    },
    Binding {
        action: BindAction::ReplayStart,
        section: "replay",
        name: "start",
        default: "home",
        label: "To the start",
    },
    Binding {
        action: BindAction::ReplayEnd,
        section: "replay",
        name: "end",
        default: "end",
        label: "To the end",
    },
    Binding {
        action: BindAction::NextHand,
        section: "replay",
        name: "next_hand",
        default: "n",
        label: "Next hand",
    },
    Binding {
        action: BindAction::PreviousHand,
        section: "replay",
        name: "previous_hand",
        default: "b",
        label: "Previous hand",
    },
    Binding {
        action: BindAction::ViewSeat(0),
        section: "replay",
        name: "view_seat_1",
        default: "1",
        label: "View seat 1",
    },
    Binding {
        action: BindAction::ViewSeat(1),
        section: "replay",
        name: "view_seat_2",
        default: "2",
        label: "View seat 2",
    },
    Binding {
        action: BindAction::ViewSeat(2),
        section: "replay",
        name: "view_seat_3",
        default: "3",
        label: "View seat 3",
    },
    Binding {
        action: BindAction::ViewSeat(3),
        section: "replay",
        name: "view_seat_4",
        default: "4",
        label: "View seat 4",
    },
    Binding {
        action: BindAction::FilterScenarios,
        section: "scenarios",
        name: "filter",
        default: "f",
        label: "Next tag filter",
    },
    Binding {
        action: BindAction::ImportScenario,
        section: "scenarios",
        name: "import",
        default: "i",
        label: "Import from a path",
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
