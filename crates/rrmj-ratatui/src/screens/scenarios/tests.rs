use ratatui::crossterm::event::{KeyCode, KeyModifiers};

use super::*;

fn key(code: KeyCode) -> Key {
    Key::new(code, KeyModifiers::NONE)
}

fn entry(title: &str, tags: &[&str]) -> ScenarioEntry {
    ScenarioEntry {
        path: PathBuf::from(title),
        id: title.into(),
        title: title.into(),
        description: String::new(),
        tags: tags.iter().map(|t| (*t).to_string()).collect(),
    }
}

fn list() -> Scenarios {
    Scenarios::new(
        Source::Player(PathBuf::from("/s")),
        vec![
            entry("chi", &["calls"]),
            entry("pinfu", &["yaku"]),
            entry("pon", &["calls"]),
        ],
    )
}

#[test]
fn f_cycles_through_the_tags_then_back_to_all() {
    let keys = Keybinds::default_map();
    let mut list = list();
    list.key(key(KeyCode::Down), &keys);
    list.key(key(KeyCode::Char('f')), &keys);
    assert_eq!(list.filter(), Some("calls"));
    assert_eq!(list.selected(), 0, "a new filter starts at the top");
    let titles: Vec<&str> = list.shown().iter().map(|e| e.title.as_str()).collect();
    assert_eq!(titles, ["chi", "pon"]);
    list.key(key(KeyCode::Char('f')), &keys);
    assert_eq!(list.filter(), Some("yaku"));
    list.key(key(KeyCode::Char('f')), &keys);
    assert_eq!(list.filter(), None);
    assert_eq!(list.shown().len(), 3);
}

#[test]
fn enter_opens_the_shown_scenario_under_the_cursor() {
    let keys = Keybinds::default_map();
    let mut list = list();
    list.key(key(KeyCode::Char('f')), &keys);
    list.key(key(KeyCode::Down), &keys);
    list.key(key(KeyCode::Down), &keys);
    assert_eq!(
        list.key(key(KeyCode::Enter), &keys),
        Outcome::Open(entry("pon", &["calls"]))
    );
}

#[test]
fn i_imports_esc_goes_back_and_an_empty_list_closes_on_enter() {
    let keys = Keybinds::default_map();
    let mut list = list();
    assert_eq!(list.key(key(KeyCode::Char('i')), &keys), Outcome::Import);
    assert_eq!(list.key(key(KeyCode::Esc), &keys), Outcome::Back);
    let mut empty = Scenarios::new(Source::Player(PathBuf::from("/s")), Vec::new());
    assert_eq!(empty.key(key(KeyCode::Enter), &keys), Outcome::Back);
}

#[test]
fn reloading_keeps_the_filter() {
    let keys = Keybinds::default_map();
    let mut list = list();
    list.key(key(KeyCode::Char('f')), &keys);
    list.reload(vec![entry("kan", &["calls"]), entry("tanyao", &["yaku"])]);
    assert_eq!(list.filter(), Some("calls"));
    assert_eq!(list.shown().len(), 1);
}
