use super::*;

#[test]
fn the_bar_rounds_up_and_never_overflows() {
    assert_eq!(Meter::new("Wall", 0, 70, 20).filled(), 0);
    assert_eq!(Meter::new("Wall", 1, 70, 20).filled(), 1);
    assert_eq!(Meter::new("Wall", 70, 70, 20).filled(), 20);
    assert_eq!(Meter::new("Wall", 99, 70, 20).filled(), 20);
    assert_eq!(Meter::new("Wall", 3, 0, 5).filled(), 5);
}

#[test]
fn the_line_shows_label_bar_and_count() {
    let theme = Theme::dark();
    let line = Meter::new("Wall", 35, 70, 4).line(&theme);
    assert_eq!(line.spans[0].content, "Wall ");
    assert_eq!(line.spans[1].content, "██░░ 35");
}
