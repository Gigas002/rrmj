use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::*;
use crate::widgets::menu_frame::{MenuLine, Props};

#[test]
fn a_recording_and_its_detail() {
    let vm = RecordingsVm {
        frame: Props {
            title: "Replays".into(),
            lines: vec![MenuLine::Item {
                label: "East 4".into(),
                detail: Some("finished".into()),
                selected: true,
            }],
            hints: Vec::new(),
        },
    };
    let mut terminal = Terminal::new(TestBackend::new(60, 24)).unwrap();
    let Ok(_) = terminal.draw(|f| draw(&vm, &Theme::dark(), f));
    let buf = terminal.backend().buffer();
    let row = |y: u16| (0..60).map(|x| buf[(x, y)].symbol()).collect::<String>();
    assert!(row(8).starts_with("┌Replays"), "{}", row(8));
    assert!(row(9).contains("> East 4 — finished"), "{}", row(9));
}
