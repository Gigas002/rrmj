use super::*;

#[test]
fn an_empty_or_relative_xdg_directory_is_ignored() {
    let dir = |named: Option<&str>| base_dir(named.map(Into::into), || "/home/p/.config".into());
    assert_eq!(dir(Some("/xdg")), Path::new("/xdg/rrmj"));
    for ignored in [None, Some(""), Some("config")] {
        assert_eq!(dir(ignored), Path::new("/home/p/.config/rrmj"));
    }
}
