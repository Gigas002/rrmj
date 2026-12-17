use super::*;

#[test]
fn every_line_from_the_scroll() {
    let vm = build(&Rules::default());
    assert_eq!(vm.lines.len(), content::line_count());
    assert_eq!(vm.scroll, 0);
}
