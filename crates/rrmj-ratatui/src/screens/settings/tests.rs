use ratatui::crossterm::event::{KeyCode, KeyModifiers};

use super::*;

fn key(code: KeyCode) -> Key {
    Key::new(code, KeyModifiers::NONE)
}

pub(super) fn prefs() -> Prefs {
    Prefs {
        theme: "default".into(),
        rules_profile: RulesProfileId::Standard,
        default_difficulty: Difficulty::Medium,
        human_seat: 3,
        cpu_step_delay_ms: rrmj_app::prefs::DEFAULT_CPU_MS,
        turn_timer_ms: 0,
        response_timer_ms: 0,
    }
}

#[test]
fn each_change_reports_and_the_theme_cycles_through_the_built_in_ones() {
    let keys = Keybinds::default_map();
    let mut screen = SettingsScreen::new(prefs());
    assert_eq!(screen.key(key(KeyCode::Enter), &keys), Outcome::Changed);
    assert_eq!(screen.prefs().theme, Theme::IDS[1]);
    assert_eq!(screen.key(key(KeyCode::Char(' ')), &keys), Outcome::Changed);
    assert_eq!(screen.prefs().theme, Theme::IDS[0]);
}

#[test]
fn the_seat_wraps_and_the_cursor_too() {
    let keys = Keybinds::default_map();
    let mut screen = SettingsScreen::new(prefs());
    for _ in 0..3 {
        screen.key(key(KeyCode::Down), &keys);
    }
    assert_eq!(screen.selected(), Field::HumanSeat);
    screen.key(key(KeyCode::Tab), &keys);
    assert_eq!(screen.prefs().human_seat, 0);
    for _ in 0..4 {
        screen.key(key(KeyCode::Down), &keys);
    }
    assert_eq!(screen.selected(), Field::Theme);
}

#[test]
fn esc_closes_and_q_quits() {
    let keys = Keybinds::default_map();
    let mut screen = SettingsScreen::new(prefs());
    assert_eq!(screen.key(key(KeyCode::Esc), &keys), Outcome::Close);
    assert_eq!(screen.key(key(KeyCode::Char('q')), &keys), Outcome::Quit);
    assert_eq!(screen.prefs(), &prefs(), "nothing changed");
}
