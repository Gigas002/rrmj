use super::*;
use crate::screens::replay::tests::replay;

#[test]
fn the_status_names_the_bound_keys_and_the_log_marks_the_cursor() {
    let replay = replay();
    let vm = build(&replay, &Keybinds::default_map());
    assert!(
        vm.status
            .ends_with("Space play/pause · Left/Right step · Tab seat · Esc back"),
        "{}",
        vm.status
    );
    assert!(vm.log[0].current);
    assert!(vm.log[1..].iter().all(|line| !line.current));
    assert_eq!(
        vm.log_title,
        format!("Event log (Up/Down scroll, {} total)", vm.log.len())
    );
    assert_eq!(vm.info[0], InfoLine::Title(replay.title()));
    assert_eq!(vm.info[7], InfoLine::Text("  East (You): 25000".into()));
}
