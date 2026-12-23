use super::*;

fn text(props: &Props, height: usize) -> Vec<String> {
    lines(props, &Theme::dark(), 30, height)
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
    let small = text(&props, 4);
    let text = text(&props, 10);
    assert_eq!(text[0], "EAST 2-2 honba 1");
    assert_eq!(text[1], "Discard");
    assert!(text[3].starts_with("Wall"), "{}", text[3]);
    assert_eq!(text[4], "Dora 3m 7p");
    assert_eq!(text[5], "Riichi sticks ×2 (1000 each)");
    assert!(text[6].starts_with("Dead wall"));

    assert_eq!(small.len(), 4, "every fact in four rows");
    assert_eq!(small[0], "EAST 2-2 honba 1 · Discard");
    assert!(small[1].ends_with(" 42"), "{}", small[1]);
    assert_eq!(small[2..], [text[4].clone(), text[5].clone()]);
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
    assert_eq!(text(&props, 10).len(), 5);
}

/// The bar was 20 cells whatever the room, so at 80 columns the count was cut off.
#[test]
fn the_wall_bar_leaves_room_for_its_count() {
    let props = Props {
        round: String::new(),
        phase: String::new(),
        live_remaining: 70,
        dora: Vec::new(),
        riichi_sticks: 0,
    };
    for width in [10, 20, 30, 60] {
        let wall = &lines(&props, &Theme::dark(), width, 10)[3];
        assert!(wall.width() <= width, "{wall} in {width}");
        assert!(wall.to_string().ends_with(" 70"));
    }
}
