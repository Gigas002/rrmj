use super::*;

fn text(props: &Props) -> Vec<String> {
    lines(props, &Theme::dark())
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn the_round_phase_wall_dora_and_sticks() {
    let props = Props {
        round: "EAST 2-2 honba 1".into(),
        phase: "Discard".into(),
        live_remaining: 42,
        dora: vec!["3m".into(), "7p".into()],
        riichi_sticks: 2,
    };
    let text = text(&props);
    assert_eq!(text[0], "EAST 2-2 honba 1");
    assert_eq!(text[1], "Discard");
    assert!(text[3].starts_with("Wall"), "{}", text[3]);
    assert_eq!(text[4], "Dora 3m 7p");
    assert_eq!(text[5], "Riichi sticks ×2 (1000 each)");
    assert!(text[6].starts_with("Dead wall"));
}

#[test]
fn no_dora_and_no_sticks_leave_their_lines_out() {
    let props = Props {
        round: String::new(),
        phase: String::new(),
        live_remaining: 0,
        dora: Vec::new(),
        riichi_sticks: 0,
    };
    assert_eq!(text(&props).len(), 5);
}
