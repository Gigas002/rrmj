use ratatui::crossterm::event::{KeyCode, KeyModifiers};
use rrmj_core::tile::Tile;

use super::*;

fn key(code: KeyCode) -> Key {
    Key::new(code, KeyModifiers::NONE)
}

fn press(table: &mut Table, code: KeyCode, menu: &ActionMenu) -> Outcome {
    table.key(key(code), &Keybinds::default_map(), menu, true)
}

fn turn() -> ActionMenu {
    ActionMenu {
        discards: vec![Tile::man(1), Tile::man(2), Tile::man(3)],
        riichi: vec![Tile::man(2)],
        can_tsumo: true,
        ..ActionMenu::default()
    }
}

#[test]
fn a_discard_is_chosen_with_the_arrows_and_played_with_enter() {
    let menu = turn();
    let mut table = Table::default();
    assert_eq!(
        press(&mut table, KeyCode::Enter, &menu),
        Outcome::Stay,
        "nothing chosen"
    );
    press(&mut table, KeyCode::Char('d'), &menu);
    assert_eq!(table.mode(), Mode::Discard);
    press(&mut table, KeyCode::Left, &menu);
    assert_eq!(table.cursor(), 2, "the cursor wraps");
    assert_eq!(
        press(&mut table, KeyCode::Enter, &menu),
        Outcome::Act(Action::Discard(Tile::man(3)))
    );
}

#[test]
fn esc_cancels_a_choice_then_pauses() {
    let menu = turn();
    let mut table = Table::default();
    press(&mut table, KeyCode::Char('i'), &menu);
    assert_eq!(table.mode(), Mode::Riichi);
    assert_eq!(press(&mut table, KeyCode::Esc, &menu), Outcome::Stay);
    assert_eq!(table.mode(), Mode::Normal);
    assert_eq!(press(&mut table, KeyCode::Esc, &menu), Outcome::Pause);
}

#[test]
fn an_action_with_one_choice_is_played_at_once() {
    let menu = ActionMenu {
        chi: vec![[Tile::man(3), Tile::man(4), Tile::man(5)]],
        kakan: vec![1],
        can_pass: true,
        ..ActionMenu::default()
    };
    let mut table = Table::default();
    assert_eq!(
        press(&mut table, KeyCode::Char('c'), &menu),
        Outcome::Act(Action::Chi {
            tiles: [Tile::man(3), Tile::man(4), Tile::man(5)]
        })
    );
    assert_eq!(
        press(&mut table, KeyCode::Char('u'), &menu),
        Outcome::Act(Action::Kan(KanIntent::Added { meld_index: 1 }))
    );
    assert_eq!(
        press(&mut table, KeyCode::Char('p'), &menu),
        Outcome::Act(Action::Pass)
    );
}

#[test]
fn c_steps_through_several_chi() {
    let chi = |a| [Tile::man(a), Tile::man(a + 1), Tile::man(a + 2)];
    let menu = ActionMenu {
        chi: vec![chi(2), chi(3), chi(4)],
        ..ActionMenu::default()
    };
    let mut table = Table::default();
    press(&mut table, KeyCode::Char('c'), &menu);
    press(&mut table, KeyCode::Char('c'), &menu);
    assert_eq!(table.choosing(), Choosing::Chi(1));
    assert_eq!(
        press(&mut table, KeyCode::Enter, &menu),
        Outcome::Act(Action::Chi { tiles: chi(3) })
    );
}

#[test]
fn an_action_not_on_offer_does_nothing() {
    let menu = turn();
    let mut table = Table::default();
    assert_eq!(press(&mut table, KeyCode::Char('r'), &menu), Outcome::Stay);
    assert_eq!(press(&mut table, KeyCode::Char('c'), &menu), Outcome::Stay);
    assert_eq!(table, Table::default());
}

#[test]
fn while_others_decide_only_pause_main_menu_and_quit_work() {
    let menu = turn();
    let keys = Keybinds::default_map();
    let mut table = Table::default();
    assert_eq!(
        table.key(key(KeyCode::Char('d')), &keys, &menu, false),
        Outcome::Stay
    );
    assert_eq!(table.mode(), Mode::Normal);
    assert_eq!(
        table.key(key(KeyCode::Esc), &keys, &menu, false),
        Outcome::Pause
    );
    assert_eq!(
        table.key(key(KeyCode::Char('m')), &keys, &menu, false),
        Outcome::MainMenu
    );
    assert_eq!(
        table.key(key(KeyCode::Char('q')), &keys, &menu, false),
        Outcome::Quit
    );
}
