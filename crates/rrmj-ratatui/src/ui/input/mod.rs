//! Keys: the terminal's key events into [`Key`]s, and [`Events`], the port they come
//! through; [`Keybinds`] maps them to what they do.
//!
//! Only presses count: some terminals also report releases and repeats, and holding a key
//! must not act twice per press.

mod key;
mod keybinds;

use std::io;
use std::time::Duration;

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

pub use key::{BindAction, KeyChord};
pub use keybinds::{BINDINGS, Binding, Keybinds, format_chord};

#[cfg(test)]
mod tests;

/// A key the screens read: a key and its modifiers.
pub type Key = KeyChord;

/// The key a terminal key event means, if it is a press; the terminals' other spellings
/// of Enter (`\r`, `\n`) are Enter.
pub fn key(e: KeyEvent) -> Option<Key> {
    if e.kind != KeyEventKind::Press {
        return None;
    }
    let code = match e.code {
        KeyCode::Char('\r' | '\n') => KeyCode::Enter,
        other => other,
    };
    Some(Key::new(code, e.modifiers))
}

/// Whether `key` is Ctrl-C: an interrupt, which stops the program at once (raw mode turns
/// it into a key instead of a signal).
pub fn is_interrupt(key: &Key) -> bool {
    key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL)
}

/// Where keys come from.
pub trait Events {
    /// The next key, waiting at most `timeout`; none if none came.
    ///
    /// # Errors
    ///
    /// The terminal's.
    fn next(&mut self, timeout: Duration) -> io::Result<Option<Key>>;
}

/// The real terminal's keys.
#[derive(Debug)]
pub struct Terminal;

impl Events for Terminal {
    fn next(&mut self, timeout: Duration) -> io::Result<Option<Key>> {
        if !event::poll(timeout)? {
            return Ok(None);
        }
        Ok(match event::read()? {
            Event::Key(e) => key(e),
            _ => None,
        })
    }
}
