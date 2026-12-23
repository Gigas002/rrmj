use ratatui::Terminal;
use ratatui::backend::TestBackend;

use rrmj_ratatui_ui::atoms::hint::Hint;

use super::*;

#[test]
fn the_lines_in_a_dialog() {
    let vm = HelpVm {
        lines: vec![
            HelpLine::Text("Keybind help".into()),
            HelpLine::Blank,
            HelpLine::Heading("At the table".into()),
        ],
        scroll: 0,
        hints: vec![Hint::new("h/Esc", "close")],
    };
    let mut terminal = Terminal::new(TestBackend::new(60, 20)).unwrap();
    let Ok(_) = terminal.draw(|f| draw(&vm, &Theme::dark(), f));
    let buf = terminal.backend().buffer();
    let row = |y: u16| (0..60).map(|x| buf[(x, y)].symbol()).collect::<String>();
    let top = (0..20).find(|y| row(*y).contains('┌')).expect("a dialog");
    assert!(row(top).contains("┌Help"), "{}", row(top));
    assert!(row(top + 1).contains("│Keybind help"), "{}", row(top + 1));
    assert!(row(top + 3).contains("│At the table"), "{}", row(top + 3));
    assert!((0..20).any(|y| row(y).contains("│h/Esc close")));
}
