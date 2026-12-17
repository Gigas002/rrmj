use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::*;

fn screen(props: &Props, width: u16, height: u16) -> Vec<String> {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    let Ok(_) = terminal.draw(|f| render(props, &Theme::dark(), f, f.area()));
    let buf = terminal.backend().buffer();
    (0..height)
        .map(|y| (0..width).map(|x| buf[(x, y)].symbol()).collect())
        .collect()
}

#[test]
fn a_form_in_the_middle_with_its_hints() {
    let props = Props {
        title: "Resume".into(),
        lines: vec![
            FormLine::Fact {
                label: "Played as".into(),
                value: "South".into(),
            },
            FormLine::Field(Field::new("Your seat", "South", true)),
            FormLine::Item {
                label: "Theme: Default".into(),
                selected: true,
            },
            FormLine::Confirm {
                label: "Load game".into(),
                selected: false,
            },
        ],
        hints: vec![Hint::new("Esc", "back")],
        width_pct: 50,
        height_pct: 50,
    };
    let rows = screen(&props, 60, 20);
    assert!(rows[5].contains("┌Resume"), "{rows:?}");
    let inside = |y: usize| rows[y].trim().trim_matches('│').trim().to_string();
    assert_eq!(inside(6), "Played as: South");
    assert_eq!(inside(7), "Your seat: South");
    assert_eq!(inside(8), "> Theme: Default");
    assert_eq!(inside(9), "> Load game");
    assert_eq!(inside(11), "Esc back");
}

#[test]
fn a_selected_item_is_highlighted_whole() {
    let theme = Theme::dark();
    let item = line(
        &FormLine::Item {
            label: "Theme: Default".into(),
            selected: true,
        },
        &theme,
    );
    assert_eq!(item.spans[0].style, theme.menu_selected_style());
}
