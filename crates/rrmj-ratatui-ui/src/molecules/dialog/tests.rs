use super::*;

fn text(buf: &Buffer) -> String {
    let area = buf.area;
    (0..area.height)
        .map(|y| {
            (0..area.width)
                .map(|x| buf[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn centring_clamps_to_the_area() {
    let area = Rect::new(0, 0, 80, 24);
    assert_eq!(centered(20, 10, area), Rect::new(30, 7, 20, 10));
    assert_eq!(centered(200, 100, area), area);
    assert_eq!(centered_percent(50, 50, area), Rect::new(20, 6, 40, 12));
}

#[test]
fn a_dialog_clears_and_frames_its_lines() {
    let theme = Theme::dark();
    let mut buf = Buffer::filled(Rect::new(0, 0, 20, 5), ratatui::buffer::Cell::new("x"));
    Dialog::new("Pause", vec![Line::from("Resume")], &theme)
        .render(Rect::new(2, 1, 12, 3), &mut buf);
    let shown = text(&buf);
    let rows: Vec<&str> = shown.lines().collect();
    assert_eq!(rows[0], "xxxxxxxxxxxxxxxxxxxx");
    assert_eq!(rows[1], "xx┌Pause─────┐xxxxxx");
    assert_eq!(rows[2], "xx│Resume    │xxxxxx");
    assert_eq!(rows[3], "xx└──────────┘xxxxxx");
}

fn dialog(lines: usize, theme: &Theme) -> Dialog<'_> {
    let lines = (0..lines)
        .map(|i| Line::from(format!("line {i}.")))
        .collect();
    Dialog::new("Pause", lines, theme).footer(Line::from("esc back"))
}

fn drawn(dialog: Dialog, percent: u16, area: Rect) -> String {
    let mut buf = Buffer::empty(area);
    let rect = dialog.area(percent, percent, area);
    dialog.render(rect, &mut buf);
    text(&buf)
}

#[test]
fn it_grows_to_its_content_and_no_further_than_the_screen() {
    let theme = Theme::dark();
    let area = Rect::new(0, 0, 40, 20);
    assert_eq!(
        dialog(2, &theme).area(50, 50, area),
        Rect::new(10, 5, 20, 10)
    );
    assert_eq!(dialog(10, &theme).area(50, 50, area).height, 14);
    assert_eq!(dialog(50, &theme).area(50, 50, area).height, 20);
}

#[test]
fn the_footer_follows_the_lines_or_holds_the_last_row() {
    let theme = Theme::dark();
    let shown = drawn(dialog(2, &theme), 100, Rect::new(0, 0, 20, 8));
    let rows: Vec<&str> = shown.lines().collect();
    assert!(rows[2].starts_with("│line 1."), "{shown}");
    assert!(rows[4].starts_with("│esc back"), "{shown}");
    for height in 3..8 {
        let shown = drawn(dialog(9, &theme), 100, Rect::new(0, 0, 20, height));
        let last = shown.lines().nth(usize::from(height) - 2);
        assert!(last.is_some_and(|r| r.starts_with("│esc back")), "{shown}");
    }
}

#[test]
fn the_line_in_focus_is_in_view() {
    let theme = Theme::dark();
    for focus in 0..9 {
        for height in 4..14 {
            let area = Rect::new(0, 0, 20, height);
            let shown = drawn(dialog(9, &theme).focus(focus), 100, area);
            assert!(shown.contains(&format!("line {focus}.")), "{shown}");
        }
    }
}

/// The rows counted are the rows drawn, or the footer would cover a line.
#[test]
fn rows_counts_what_the_paragraph_wraps_to() {
    let lines = [
        "",
        "short",
        "  > Your seat: South (recommended), and more to say about it",
        "Unsaved match will be lost — press m again to leave",
        "/home/player/.local/share/rrmj/recordings/a-long-file-name.rrmj.json",
        "Saved to /home/player/.local/share/rrmj/match.rrmj.json and more",
    ];
    for text in lines {
        for width in 6..60 {
            let area = Rect::new(0, 0, width, 40);
            let mut buf = Buffer::empty(area);
            Paragraph::new(vec![Line::from(text), Line::from("#")])
                .wrap(Wrap { trim: false })
                .render(area, &mut buf);
            let drawn = (0..40).find(|y| buf[(0, *y)].symbol() == "#");
            let counted = rows(&Line::from(text), usize::from(width));
            assert_eq!(drawn.map(usize::from), Some(counted), "{text:?} in {width}");
        }
    }
}
