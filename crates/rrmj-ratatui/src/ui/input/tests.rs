use ratatui::crossterm::event::KeyEventState;

use super::*;

fn event(code: KeyCode, kind: KeyEventKind) -> KeyEvent {
    KeyEvent {
        code,
        modifiers: KeyModifiers::NONE,
        kind,
        state: KeyEventState::NONE,
    }
}

#[test]
fn only_presses_count() {
    let press = event(KeyCode::Char('q'), KeyEventKind::Press);
    assert_eq!(
        key(press),
        Some(Key::new(KeyCode::Char('q'), KeyModifiers::NONE))
    );
    assert_eq!(key(event(KeyCode::Char('q'), KeyEventKind::Release)), None);
    assert_eq!(key(event(KeyCode::Char('q'), KeyEventKind::Repeat)), None);
}

#[test]
fn every_spelling_of_enter_is_enter() {
    for code in [KeyCode::Enter, KeyCode::Char('\r'), KeyCode::Char('\n')] {
        let pressed = key(event(code, KeyEventKind::Press)).unwrap();
        assert_eq!(pressed.code, KeyCode::Enter);
    }
}

#[test]
fn ctrl_c_is_an_interrupt_and_c_is_not() {
    assert!(is_interrupt(&Key::new(
        KeyCode::Char('c'),
        KeyModifiers::CONTROL
    )));
    assert!(!is_interrupt(&Key::new(
        KeyCode::Char('c'),
        KeyModifiers::NONE
    )));
}
