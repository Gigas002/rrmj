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

#[test]
fn the_hand_and_the_log_cursor_show_on_a_short_terminal() {
    let keys = Keybinds::default_map();
    let mut replay = replay();
    let end = crate::ui::input::Key::new(
        ratatui::crossterm::event::KeyCode::End,
        ratatui::crossterm::event::KeyModifiers::NONE,
    );
    for at_end in [false, true] {
        if at_end {
            replay.key(end, &keys, std::time::Duration::ZERO).unwrap();
        }
        let vm = build(&replay, &keys);
        let current = vm.log.iter().find(|line| line.current).unwrap();
        for height in [60, 40, 30, 24, 16] {
            let mut terminal = Terminal::new(TestBackend::new(80, height)).unwrap();
            let Ok(_) = terminal.draw(|f| draw(&vm, &Theme::dark(), f));
            let buf = terminal.backend().buffer();
            let rows = (0..height)
                .map(|y| (0..80).map(|x| buf[(x, y)].symbol()).collect::<String>())
                .collect::<Vec<_>>()
                .join("\n");
            let shown: String = current.text.chars().take(30).collect();
            assert!(rows.contains(shown.trim_end()), "{height}:\n{rows}");
            let crate::widgets::seat_panel::Hand::Own(tiles) = &vm.playfield.seats[0].hand else {
                panic!("the seat shown has its tiles");
            };
            let hand: Vec<&str> = tiles.iter().map(|tile| tile.label.as_str()).collect();
            assert!(rows.contains(&hand.join(" ")), "{height}:\n{rows}");
        }
    }
}
