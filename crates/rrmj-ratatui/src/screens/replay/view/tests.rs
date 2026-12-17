use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::*;
use crate::screens::replay::tests::replay;
use crate::screens::replay::view_model::build;
use crate::ui::input::Keybinds;

#[test]
fn the_board_the_status_and_the_two_panels() {
    let vm = build(&replay(), &Keybinds::default_map());
    let mut terminal = Terminal::new(TestBackend::new(120, 50)).unwrap();
    let Ok(_) = terminal.draw(|f| draw(&vm, &Theme::dark(), f));
    let buf = terminal.backend().buffer();
    let rows: Vec<String> = (0..50)
        .map(|y| (0..120).map(|x| buf[(x, y)].symbol()).collect())
        .collect();
    assert!(rows[0].starts_with("┌Replay"), "{}", rows[0]);
    let status = rows.iter().position(|r| r.contains("Space play/pause"));
    let panels = rows
        .iter()
        .position(|r| r.contains("┌Replay info") && r.contains("┌Event log"));
    assert!(
        matches!((status, panels), (Some(s), Some(p)) if s < p),
        "{rows:#?}"
    );
    let log = rows.iter().find(|r| r.contains("· match start"));
    assert!(log.is_some(), "the log's first line is shown");
}
