use super::unix_timestamp_string;

#[test]
fn a_timestamp_is_whole_seconds() {
    let stamp = unix_timestamp_string();
    assert!(!stamp.is_empty());
    assert!(stamp.bytes().all(|b| b.is_ascii_digit()), "{stamp}");
}
