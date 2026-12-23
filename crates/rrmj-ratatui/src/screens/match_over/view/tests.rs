use ratatui::Terminal;
use ratatui::backend::TestBackend;
use rrmj_app::text::SeatNames;

use super::*;
use crate::screens::match_over::MatchOver;
use crate::screens::match_over::view_model::build;
use crate::ui::input::Keybinds;

#[test]
fn the_scores_in_the_middle() {
    let vm = build(
        &MatchOver::new([25_000; 4], SeatNames::new(0, 0)),
        &Keybinds::default_map(),
    );
    let mut terminal = Terminal::new(TestBackend::new(60, 30)).unwrap();
    let Ok(_) = terminal.draw(|f| draw(&vm, &Theme::dark(), f));
    let buf = terminal.backend().buffer();
    let row = |y: u16| (0..60).map(|x| buf[(x, y)].symbol()).collect::<String>();
    let top = (0..30).find(|y| row(*y).contains('┌')).expect("a dialog");
    assert!(row(top).contains("┌Match over"), "{}", row(top));
    assert!(
        row(top + 1).contains("│1. East (You): 25000"),
        "{}",
        row(top + 1)
    );
}
