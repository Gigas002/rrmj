/// Without texts installed (these tests install none) a key shows itself.
#[test]
#[cfg(not(feature = "repo-texts"))]
fn a_key_without_a_text_shows_itself() {
    assert_eq!(t!("resume"), "resume");
    assert_eq!(t!("step", count = 3), "step");
}

#[test]
#[cfg(feature = "repo-texts")]
fn a_key_without_a_text_shows_itself() {
    assert_eq!(t!("no-such-text"), "no-such-text");
    assert_eq!(t!("no-such-text", count = 3), "no-such-text");
}
