use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::*;
use crate::screens::pause::view_model::build;
use crate::screens::pause::{Item, Pause};
use crate::ui::input::Keybinds;

#[test]
fn the_menu_in_the_middle() {
    let vm = build(&Pause::at(Item::Save), &Keybinds::default_map());
    let mut terminal = Terminal::new(TestBackend::new(60, 30)).unwrap();
    let Ok(_) = terminal.draw(|f| draw(&vm, &Theme::dark(), f));
    let buf = terminal.backend().buffer();
    let row = |y: u16| (0..60).map(|x| buf[(x, y)].symbol()).collect::<String>();
    let top = (0..30).find(|y| row(*y).contains('┌')).expect("a dialog");
    assert!(row(top).contains("┌Pause"), "{}", row(top));
    assert!(row(top + 1).contains("│Game paused"), "{}", row(top + 1));
    assert!(row(top + 4).contains("│> Save game…"), "{}", row(top + 4));
}
