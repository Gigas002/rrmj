use super::*;

fn flow(pieces: &[&'static str], width: usize) -> Vec<String> {
    let pieces = pieces.iter().map(|&p| Line::from(p)).collect();
    lines(pieces, "  ", width)
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn pieces_share_a_line_until_the_next_does_not_fit() {
    assert_eq!(flow(&["Ron", "Pon", "Pass"], 14), ["Ron  Pon  Pass"]);
    assert_eq!(flow(&["Ron", "Pon", "Pass"], 13), ["Ron  Pon", "Pass"]);
}

#[test]
fn a_piece_too_wide_stands_alone_whole() {
    assert_eq!(flow(&["a", "too wide", "b"], 4), ["a", "too wide", "b"]);
    assert!(flow(&[], 4).is_empty());
}
