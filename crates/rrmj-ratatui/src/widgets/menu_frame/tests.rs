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
fn the_art_the_box_and_the_hints() {
    let props = Props {
        title: "Main menu".into(),
        lines: vec![
            MenuLine::Item {
                label: "Start".into(),
                detail: None,
                selected: true,
            },
            MenuLine::Item {
                label: "Load".into(),
                detail: Some("2 saves".into()),
                selected: false,
            },
            MenuLine::Blank,
            MenuLine::Hint("f filter".into()),
        ],
        hints: vec![Hint::new("q", "quit")],
    };
    let rows = screen(&props, 40, 20);
    assert!(rows[0].starts_with("┌rrmj"), "{rows:?}");
    assert!(rows[2].contains("██████"), "{rows:?}");
    assert!(rows[8].starts_with("┌Main menu"), "{rows:?}");
    assert_eq!(rows[9].trim_matches(|c| c == '│' || c == ' '), "> Start");
    assert_eq!(
        rows[10].trim_matches(|c| c == '│' || c == ' '),
        "Load — 2 saves"
    );
    assert_eq!(rows[12].trim_matches(|c| c == '│' || c == ' '), "f filter");
    assert_eq!(rows[17].trim(), "q quit");
}

/// A long list was cut at the bottom of the box: the cursor moved on, out of sight.
#[test]
fn the_cursor_of_a_long_list_stays_in_view() {
    for (width, height) in [(80, 50), (80, 24), (40, 10), (40, 5)] {
        for selected in [0, 11, 25, 49] {
            let items = (0..50).map(|i| MenuLine::Item {
                label: format!("item {i}."),
                detail: None,
                selected: i == selected,
            });
            let props = Props {
                title: "Scenarios".into(),
                lines: items.collect(),
                hints: vec![Hint::new("q", "quit")],
            };
            let rows = screen(&props, width, height);
            let cursor = format!("> item {selected}.");
            assert!(rows.iter().any(|r| r.contains(&cursor)), "{rows:#?}");
            assert!(rows.iter().any(|r| r.contains("q quit")), "{rows:#?}");
        }
    }
}

/// Titles come from files anyone may have written: an escape sequence in one must not reach
/// the terminal.
#[test]
fn control_characters_in_a_title_are_not_drawn() {
    let props = Props {
        title: "Scenarios".into(),
        lines: vec![MenuLine::Item {
            label: "a\u{1b}[31mb\u{7}\u{9b}2Jc\r\nd".into(),
            detail: None,
            selected: false,
        }],
        hints: Vec::new(),
    };
    let rows = screen(&props, 60, 20);
    let shown = rows.join("\n");
    assert!(shown.contains("a[31mb"), "{shown}");
    assert!(!rows.iter().any(|row| row.contains(char::is_control)));
}
