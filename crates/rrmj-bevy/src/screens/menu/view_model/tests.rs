use std::path::PathBuf;

use rrmj_app::MatchSetup;

use super::*;

fn sample_state(page: MenuPage) -> MenuState {
    MenuState {
        page,
        setup: MatchSetup::new(
            rrmj_core::ai::Difficulty::Medium,
            0,
            rrmj_app::Timers::default(),
        ),
        saves: Vec::new(),
        packs: Vec::new(),
        selected: 0,
        notice: String::new(),
        preview_mode: true,
        assets_dir: PathBuf::new(),
        revision: 1,
    }
}

#[test]
fn home_vm_lists_four_primary_actions_and_five_showcase_tiles() {
    let state = sample_state(MenuPage::Home);
    let vm = build(&state, &Settings::default(), None);
    assert_eq!(vm.home_items.len(), 4);
    assert_eq!(vm.showcase_tiles, ["1m", "2m", "3m", "5mr", "rd"]);
}

#[test]
fn new_game_vm_reflects_human_seat_and_timers() {
    let mut state = sample_state(MenuPage::NewGame);
    state.setup.next_human_seat();
    let vm = build(&state, &Settings::default(), None);
    assert_eq!(vm.setup_seats[1].1, "Human");
    assert_eq!(vm.setup_fields[0].1, "South");
}

#[test]
fn settings_vm_shows_active_pack_name() {
    let state = sample_state(MenuPage::Settings);
    let vm = build(&state, &Settings::default(), Some("Sakura Parlour"));
    let pack_row = vm
        .setting_rows
        .iter()
        .find(|(_, _, action)| *action == MenuAction::SettingPack)
        .unwrap();
    assert_eq!(pack_row.1, "Sakura Parlour");
}
