use rrmj_core::tile::Tile;

use super::*;

fn labels(props: &Props) -> Vec<String> {
    props
        .lines
        .iter()
        .map(|l| line(l, &Theme::dark()).to_string())
        .collect()
}

#[test]
fn a_call_lists_ron_chi_and_pass_with_their_keys() {
    let menu = ActionMenu {
        can_ron: true,
        can_pass: true,
        chi: vec![
            [Tile::man(3), Tile::man(4), Tile::man(5)],
            [Tile::man(4), Tile::man(5), Tile::man(6)],
        ],
        ..ActionMenu::default()
    };
    let keys = Keybinds::default_map();
    let props = props(&menu, true, Choosing::Chi(1), Some("4 s".into()), &keys);
    assert_eq!(
        labels(&props),
        [
            "Time left: 4 s",
            "Ron (r)",
            "Chi (c)",
            "  chi 1: 3m 4m 5m",
            "> chi 2: 4m 5m 6m",
            "Left/Right or c choose chi, Enter confirm, Esc cancel",
            "Pass (p)",
        ]
    );
    assert!(matches!(
        &props.lines[1],
        ActionLine::Action {
            tone: Tone::Danger,
            ..
        }
    ));
    let rows: Vec<String> = rows(&props, &Theme::dark(), 60)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        rows,
        [
            "Time left: 4 s  Ron (r)  Chi (c)  Pass (p)",
            "  chi 1: 3m 4m 5m  > chi 2: 4m 5m 6m",
            "Left/Right or c choose chi, Enter confirm, Esc cancel",
        ],
        "all in the bar's rows on a short terminal"
    );
}

#[test]
fn a_turn_lists_its_actions_and_how_to_choose_a_tile() {
    let menu = ActionMenu {
        discards: vec![Tile::man(1)],
        riichi: vec![Tile::man(1)],
        kakan: vec![0, 2],
        can_tsumo: true,
        ..ActionMenu::default()
    };
    let keys = Keybinds::default_map();
    let props = props(&menu, true, Choosing::AddedKan(1), None, &keys);
    assert_eq!(
        labels(&props),
        [
            "Tsumo (t)",
            "Riichi (i)",
            "Added kan (u)",
            "  meld 1 (open pon #1)",
            "> meld 2 (open pon #3)",
            "Discard (d)",
            "Left/Right choose tile, Enter confirm, Esc cancel",
        ]
    );
}

#[test]
fn not_our_turn_says_what_keys_still_do() {
    let keys = Keybinds::default_map();
    let props = props(
        &ActionMenu::default(),
        false,
        Choosing::Nothing,
        None,
        &keys,
    );
    assert_eq!(labels(&props), ["Waiting…  (Esc pause, m main menu)"]);
}
