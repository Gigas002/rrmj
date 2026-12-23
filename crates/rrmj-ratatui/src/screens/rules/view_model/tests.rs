use super::*;
use crate::screens::rules::content::tests::repo_lines;

#[test]
fn every_line_from_the_scroll() {
    let vm = build(&Rules::new(repo_lines()), &Keybinds::default_map());
    assert_eq!(vm.lines.len(), repo_lines().len());
    assert_eq!(vm.scroll, 0);
}
