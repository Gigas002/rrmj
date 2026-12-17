use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::*;
use crate::screens::scores::view_model::Standing;

#[test]
fn the_header_and_a_row_per_seat() {
    let vm = ScoresVm {
        header: "EAST round 1-1".into(),
        standings: vec![Standing {
            place: 1,
            name: "East (You)  (you)".into(),
            score: 25_000,
            you: true,
        }],
        footer: "s or Esc to close".into(),
    };
    let mut terminal = Terminal::new(TestBackend::new(80, 30)).unwrap();
    let Ok(_) = terminal.draw(|f| draw(&vm, &Theme::dark(), f));
    let buf = terminal.backend().buffer();
    let row = |y: u16| (0..80).map(|x| buf[(x, y)].symbol()).collect::<String>();
    let top = (0..30).find(|y| row(*y).contains('┌')).expect("a dialog");
    assert!(row(top).contains("┌Scores"), "{}", row(top));
    assert!(
        row(top + 3).contains("│1. East (You)  (you)   25000"),
        "{}",
        row(top + 3)
    );
    assert!(
        row(top + 5).contains("│s or Esc to close"),
        "{}",
        row(top + 5)
    );
}
