use super::*;

#[test]
fn exit_codes_distinguish_bad_usage_from_runtime_failure() {
    let cfg = AppError::Config {
        path: PathBuf::from("config.toml"),
        detail: "unknown field".into(),
    };
    assert_eq!(cfg.exit_code(), 2);
    assert!(cfg.to_string().contains("config.toml"));
    assert_eq!(AppError::GuiExit.exit_code(), 1);
}
