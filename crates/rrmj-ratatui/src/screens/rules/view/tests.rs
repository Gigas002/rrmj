use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::*;
use crate::screens::rules::Rules;
use crate::screens::rules::content::tests::repo_lines;
use crate::screens::rules::view_model::build;
use crate::ui::input::Keybinds;

#[test]
fn the_cheatsheet_keeps_its_indents() {
    let vm = build(&Rules::new(repo_lines()), &Keybinds::default_map());
    let mut terminal = Terminal::new(TestBackend::new(120, 60)).unwrap();
    let Ok(_) = terminal.draw(|f| draw(&vm, &Theme::dark(), f));
    let buf = terminal.backend().buffer();
    let rows: Vec<String> = (0..60)
        .map(|y| (0..120).map(|x| buf[(x, y)].symbol()).collect())
        .collect();
    assert!(
        rows.iter()
            .any(|r| r.contains("┌Riichi Mahjong Cheatsheet")),
        "{rows:#?}"
    );
    assert!(
        rows.iter().any(|r| r.contains("└Up/Down scroll")),
        "how to scroll and close it is always in view: {rows:#?}"
    );
    assert!(
        rows.iter().any(|r| r.contains("│    ex:")),
        "an example keeps its indent: {rows:#?}"
    );
}
