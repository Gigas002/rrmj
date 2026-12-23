use super::*;

#[test]
fn a_file_over_the_limit_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.json");
    fs::write(&path, "12345").unwrap();
    assert_eq!(read_at_most(&path, 5).unwrap(), "12345");
    assert!(read_at_most(&path, 4).is_err());
}

#[test]
fn only_a_regular_file_is_read() {
    let dir = tempfile::tempdir().unwrap();
    let err = read_text(dir.path()).unwrap_err().to_string();
    assert!(err.ends_with("not a regular file"), "{err}");
}

/// A pipe in a scenario pack froze the game: opening one waits for a writer.
#[cfg(unix)]
#[test]
fn a_pipe_is_refused_without_waiting_for_it() {
    let dir = tempfile::tempdir().unwrap();
    let pipe = dir.path().join("pipe.json");
    let made = std::process::Command::new("mkfifo").arg(&pipe).status();
    if made.is_ok_and(|status| status.success()) {
        assert!(read_text(&pipe).is_err());
        let device = read_text(Path::new("/dev/zero")).unwrap_err().to_string();
        assert!(device.ends_with("not a regular file"), "{device}");
    }
}

#[test]
fn writing_replaces_the_whole_file_and_leaves_nothing_beside_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("new/a.json");
    write_text(&path, "a longer first text").unwrap();
    write_text(&path, "second").unwrap();
    assert_eq!(read_text(&path).unwrap(), "second");
    assert_eq!(fs::read_dir(dir.path().join("new")).unwrap().count(), 1);
}

/// A config file kept in a dotfiles repository is a link: renaming over it would cut it off.
#[cfg(unix)]
#[test]
fn writing_through_a_link_keeps_the_link() {
    let dir = tempfile::tempdir().unwrap();
    let real = dir.path().join("real.toml");
    let link = dir.path().join("link.toml");
    fs::write(&real, "old").unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    write_text(&link, "new").unwrap();
    assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
    assert_eq!(fs::read_to_string(&real).unwrap(), "new");
}
