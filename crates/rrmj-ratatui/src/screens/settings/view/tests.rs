use ratatui::Terminal;
use ratatui::backend::TestBackend;
use rrmj_ratatui_ui::atoms::hint::Hint;

use super::*;
use crate::widgets::form_dialog::{FormLine, Props};

#[test]
fn the_preferences_and_the_hints() {
    let vm = SettingsVm {
        dialog: Props {
            title: "Settings".into(),
            lines: vec![FormLine::Item {
                label: "Theme: Default".into(),
                selected: true,
            }],
            hints: vec![Hint::new("Esc", "save & back")],
            width_pct: 80,
            height_pct: 75,
        },
    };
    let mut terminal = Terminal::new(TestBackend::new(50, 20)).unwrap();
    let Ok(_) = terminal.draw(|f| draw(&vm, &Theme::dark(), f));
    let buf = terminal.backend().buffer();
    let row = |y: u16| (0..50).map(|x| buf[(x, y)].symbol()).collect::<String>();
    let top = (0..20).find(|y| row(*y).contains('┌')).expect("a dialog");
    assert!(top > 0, "centred, not at the top");
    assert!(row(top).contains("┌Settings"), "{}", row(top));
    assert!(
        row(top + 1).contains("│> Theme: Default"),
        "{}",
        row(top + 1)
    );
    assert!(
        row(top + 3).contains("│Esc save & back"),
        "{}",
        row(top + 3)
    );
}
