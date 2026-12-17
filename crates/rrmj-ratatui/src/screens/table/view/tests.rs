use ratatui::Terminal;
use ratatui::backend::TestBackend;
use rrmj_app::ActionMenu;
use rrmj_core::agent::PlayerView;
use rrmj_core::game::Game;
use rrmj_core::rules::RulesConfig;

use super::*;
use crate::screens::table::Table;
use crate::screens::table::view_model::{TableData, build};
use crate::ui::input::Keybinds;

#[test]
fn the_playfield_the_actions_and_the_status_line() {
    let game = Game::new(RulesConfig::standard(), 7).unwrap();
    let view = PlayerView::from_game(&game, 0);
    let menu = ActionMenu {
        can_tsumo: true,
        ..ActionMenu::default()
    };
    let data = TableData {
        view: &view,
        live_remaining: 70,
        turn_seat: Some(0),
        menu: &menu,
        pending: true,
        timer: None,
        aka_dora: true,
        message: "Match started",
    };
    let vm = build(&Table::default(), &data, &Keybinds::default_map());
    let mut terminal = Terminal::new(TestBackend::new(100, 40)).unwrap();
    let Ok(_) = terminal.draw(|f| draw(&vm, &Theme::dark(), f));
    let buf = terminal.backend().buffer();
    let row = |y: u16| (0..100).map(|x| buf[(x, y)].symbol()).collect::<String>();
    assert!(row(31).starts_with("┌Actions"), "{}", row(31));
    assert!(row(32).contains("Tsumo (t)"), "{}", row(32));
    assert!(
        row(37).starts_with("Your decision — normal  Match started"),
        "{}",
        row(37)
    );
}
