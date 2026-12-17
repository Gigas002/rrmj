use std::io;
use std::path::PathBuf;

use super::*;

#[test]
fn every_error_names_its_input() {
    let io = || io::Error::new(io::ErrorKind::PermissionDenied, "denied");
    let path = PathBuf::from("/data/rrmj/save.json");
    for err in [
        Error::Read {
            path: path.clone(),
            source: io(),
        },
        Error::Write {
            path: path.clone(),
            source: io(),
        },
        Error::List {
            path: path.clone(),
            source: io(),
        },
        Error::Format {
            origin: path.display().to_string(),
            detail: "eof".into(),
        },
        Error::Engine {
            origin: path.display().to_string(),
            source: rrmj_core::Error::UnsupportedFormatVersion(9),
        },
    ] {
        assert!(err.to_string().contains("/data/rrmj/save.json"), "{err}");
    }
}
