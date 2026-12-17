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
