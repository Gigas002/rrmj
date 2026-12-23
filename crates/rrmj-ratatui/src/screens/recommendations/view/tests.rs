use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::*;

fn screen(vm: &RecommendationsVm) -> Vec<String> {
    let mut terminal = Terminal::new(TestBackend::new(60, 20)).unwrap();
    let Ok(_) = terminal.draw(|f| draw(vm, &Theme::dark(), f));
    let buf = terminal.backend().buffer();
    (0..20)
        .map(|y| (0..60).map(|x| buf[(x, y)].symbol()).collect())
        .collect()
}

#[test]
fn the_list_starts_at_the_scroll() {
    let lines: Vec<RecLine> = (0..30)
        .map(|i| RecLine::Text(format!("line {i}")))
        .collect();
    let rows = screen(&RecommendationsVm {
        lines,
        scroll: 5,
        hints: Vec::new(),
    });
    let top = rows.iter().position(|r| r.contains('┌')).expect("a dialog");
    assert!(rows[top].contains("┌Recommendations"), "{rows:?}");
    assert!(rows[top + 1].contains("│line 5 "), "{rows:?}");
}
