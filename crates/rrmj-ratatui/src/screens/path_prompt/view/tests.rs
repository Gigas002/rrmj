use std::path::PathBuf;

use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::*;
use crate::screens::path_prompt::view_model::build;
use crate::screens::path_prompt::{PathPrompt, Purpose};
use crate::ui::input::Keybinds;

#[test]
fn the_path_and_its_cursor() {
    let prompt = PathPrompt::new(Purpose::Save, &PathBuf::from("/s/a.json"));
    let vm = build(&prompt, &Keybinds::default_map());
    let mut terminal = Terminal::new(TestBackend::new(80, 30)).unwrap();
    let Ok(_) = terminal.draw(|f| draw(&vm, &Theme::dark(), f));
    let buf = terminal.backend().buffer();
    let row = |y: u16| (0..80).map(|x| buf[(x, y)].symbol()).collect::<String>();
    let top = (0..30).find(|y| row(*y).contains('┌')).expect("a dialog");
    assert!(row(top).contains("┌Save game"), "{}", row(top));
    assert!(row(top + 3).contains("│/s/a.json "), "{}", row(top + 3));
    assert!(
        row(top + 5).contains("Enter save  Esc cancel"),
        "{}",
        row(top + 5)
    );
}
