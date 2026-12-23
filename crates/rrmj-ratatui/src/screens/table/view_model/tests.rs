use rrmj_core::game::Game;
use rrmj_core::rules::RulesConfig;
use rrmj_ratatui_ui::atoms::tile::Emphasis;

use super::*;
use crate::widgets::seat_panel::Hand;

#[test]
fn copies_of_a_tile_are_told_apart() {
    let hand = [Tile::man(8), Tile::man(8), Tile::sou(1)];
    let choices = hand.to_vec();
    assert_eq!(hand_index(&hand, &choices, 0), Some(0));
    assert_eq!(hand_index(&hand, &choices, 1), Some(1));
    assert_eq!(hand_index(&hand, &choices, 2), Some(2));
    assert_eq!(hand_index(&hand, &choices, 3), None);
}

#[test]
fn the_discard_under_the_cursor_is_selected_in_the_hand() {
    let game = Game::new(RulesConfig::standard(), 7).unwrap();
    let view = PlayerView::from_game(&game, 0);
    let hand = playfield::sorted_hand(&view);
    let menu = ActionMenu {
        discards: hand.clone(),
        ..ActionMenu::default()
    };
    let mut table = Table::default();
    let keys = Keybinds::default_map();
    let key =
        |code| crate::ui::input::Key::new(code, ratatui::crossterm::event::KeyModifiers::NONE);
    table.key(
        key(ratatui::crossterm::event::KeyCode::Char('d')),
        &keys,
        &menu,
        true,
    );
    table.key(
        key(ratatui::crossterm::event::KeyCode::Right),
        &keys,
        &menu,
        true,
    );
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
    let vm = build(&table, &data, &keys);
    let Hand::Own(tiles) = &vm.playfield.seats[0].hand else {
        panic!("the human's hand is shown");
    };
    assert_eq!(tiles[1].emphasis, Emphasis::Selected);
    assert_eq!(vm.status, "Your decision — pick discard");
    assert_eq!(vm.message, "Match started");

    let waiting = build(
        &Table::default(),
        &TableData {
            pending: false,
            ..data
        },
        &keys,
    );
    assert_eq!(waiting.status, "Waiting…  (Esc pause, m main menu)");
}
