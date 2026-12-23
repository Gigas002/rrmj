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
        furiten: false,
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

/// The screen as text, `width` by `height`.
fn screen(view: &PlayerView, menu: &ActionMenu, width: u16, height: u16) -> String {
    let data = TableData {
        view,
        live_remaining: 4,
        furiten: false,
        turn_seat: Some(0),
        menu,
        pending: true,
        timer: Some("turn 28 s".into()),
        aka_dora: true,
        message: "",
    };
    let vm = build(&Table::default(), &data, &Keybinds::default_map());
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    let Ok(_) = terminal.draw(|f| draw(&vm, &Theme::dark(), f));
    let buf = terminal.backend().buffer();
    let rows = (0..height).map(|y| (0..width).map(|x| buf[(x, y)].symbol()).collect::<String>());
    rows.collect::<Vec<_>>().join("\n")
}

/// A late table: full rivers, and `melds` pons for every seat.
fn late_table(melds: usize) -> PlayerView {
    use rrmj_core::hand::Meld;
    use rrmj_core::tile::Tile;
    let game = Game::new(RulesConfig::standard(), 7).unwrap();
    let mut view = PlayerView::from_game(&game, 0);
    view.own_concealed.truncate(14 - 3 * melds);
    for (seat, shown) in view.seats.iter_mut().enumerate() {
        let tile = Tile::sou(seat as u8 + 1);
        shown.melds = vec![Meld::pon([tile; 3], tile).unwrap(); melds];
        shown.discards = vec![Tile::man(7); 20];
        shown.discards.push(Tile::pin(seat as u8 + 1));
    }
    view
}

/// The hand came last in its panel, under the river: at 80x24 no tile of it was ever
/// drawn, and at 100x30 it was gone with the first discard.
#[test]
fn the_own_hand_shows_at_every_size() {
    let menu = ActionMenu::default();
    for melds in [0, 1, 4] {
        let view = late_table(melds);
        let hand: Vec<String> = crate::widgets::playfield::sorted_hand(&view)
            .iter()
            .map(ToString::to_string)
            .collect();
        for (width, height) in [
            (200, 60),
            (120, 45),
            (100, 30),
            (80, 24),
            (80, 20),
            (60, 16),
            (50, 10),
            (50, 7),
            (50, 3),
            (50, 1),
        ] {
            let screen = screen(&view, &menu, width, height);
            assert!(
                screen.contains(&hand.join(" ")),
                "{melds} melds at {width}x{height}:\n{screen}"
            );
        }
    }
}

/// At 80x24 every seat's score, melds and latest discard, the round, the wall, the dora and
/// every action are on the screen too.
#[test]
fn a_late_table_fits_80_by_24() {
    let menu = ActionMenu {
        can_ron: true,
        can_pon: true,
        can_open_kan: true,
        can_pass: true,
        chi: vec![[rrmj_core::tile::Tile::man(3); 3]; 3],
        ..ActionMenu::default()
    };
    let screen = screen(&late_table(4), &menu, 80, 24);
    assert_eq!(screen.matches(" 25000").count(), 4, "\n{screen}");
    for seat in 1..=4 {
        let meld = format!("[{seat}s {seat}s {seat}s]");
        assert_eq!(screen.matches(&meld).count(), 4, "{meld}\n{screen}");
        assert!(screen.contains(&format!("7m {seat}p")), "\n{screen}");
    }
    for shown in [
        "East 1", "░ 4", "Dora", "28 s", "Ron (r)", "Pon (o)", "chi 3", "Open kan", "Pass (p)",
    ] {
        assert!(screen.contains(shown), "{shown}\n{screen}");
    }
}
