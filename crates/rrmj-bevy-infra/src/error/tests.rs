use super::*;

#[test]
fn every_error_names_its_input() {
    let read = Error::Read {
        path: PathBuf::from("tiles/1m.svg"),
        source: io::Error::from(io::ErrorKind::NotFound),
    };
    assert!(read.to_string().contains("tiles/1m.svg"));

    let unsafe_path = Error::UnsafePath {
        manifest: PathBuf::from("pack.toml"),
        relative: "../secret.png".into(),
    };
    assert!(unsafe_path.to_string().contains("pack.toml"));
    assert!(unsafe_path.to_string().contains("../secret.png"));

    let missing = Error::PackNotFound {
        name: "sakura".into(),
    };
    assert!(missing.to_string().contains("sakura"));
}
