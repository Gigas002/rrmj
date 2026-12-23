use super::*;

#[test]
fn the_offset_range() {
    assert_eq!(max_offset(10, 4), 6);
    assert_eq!(max_offset(3, 4), 0);
}

#[test]
fn it_shows_the_window_from_the_offset() {
    let theme = Theme::dark();
    let lines: Vec<Line> = (1..=6).map(|i| Line::from(format!("line {i}"))).collect();
    let mut buf = Buffer::empty(Rect::new(0, 0, 10, 4));
    ScrollView::new("Log", lines, 2, &theme).render(buf.area, &mut buf);
    let row = |y| (0..10).map(|x| buf[(x, y)].symbol()).collect::<String>();
    assert_eq!(row(1), "│line 3  │");
    assert_eq!(row(2), "│line 4  │");
}

#[test]
fn the_cursor_is_always_in_the_window() {
    for (total, visible) in [(0, 0), (3, 10), (50, 7), (50, 1), (50, 50)] {
        for cursor in 0..total {
            let offset = offset_showing(cursor, total, visible);
            assert!(offset <= cursor && cursor < offset + visible);
            assert!(offset <= max_offset(total, visible));
        }
    }
    assert_eq!(offset_showing(25, 50, 7), 22);
}
