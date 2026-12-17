use super::*;

fn hints() -> Vec<Hint> {
    vec![
        Hint::new("↑/↓", "navigate"),
        Hint::new("enter", "select"),
        Hint::new("esc", "back"),
    ]
}

#[test]
fn hints_are_spaced_and_dropped_whole() {
    let theme = Theme::dark();
    let hints = hints();
    let all: String = Hints::new(&hints, &theme)
        .line(None)
        .spans
        .iter()
        .map(|s| s.content.to_string())
        .collect();
    assert_eq!(all, "↑/↓ navigate  enter select  esc back");
    let narrow: String = Hints::new(&hints, &theme)
        .line(Some(26))
        .spans
        .iter()
        .map(|s| s.content.to_string())
        .collect();
    assert_eq!(narrow, "↑/↓ navigate  enter select");
}

#[test]
fn the_widget_fits_its_area() {
    let theme = Theme::dark();
    let hints = hints();
    let mut buf = Buffer::empty(Rect::new(0, 0, 14, 1));
    Hints::new(&hints, &theme).render(buf.area, &mut buf);
    let row: String = (0..14).map(|x| buf[(x, 0)].symbol()).collect();
    assert_eq!(row, "↑/↓ navigate  ");
}
