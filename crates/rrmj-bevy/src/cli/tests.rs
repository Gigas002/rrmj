use super::*;

#[test]
fn cli_parses_assets_pack_and_no_config() {
    let cli = Cli::try_parse_from([
        "rrmj-bevy",
        "--no-config",
        "--assets",
        "assets",
        "--pack",
        "sakura",
    ])
    .unwrap();
    assert!(cli.no_config);
    assert_eq!(cli.assets, Some(PathBuf::from("assets")));
    assert_eq!(cli.pack.as_deref(), Some("sakura"));
}

#[test]
fn config_and_no_config_conflict() {
    assert!(Cli::try_parse_from(["rrmj-bevy", "--config", "a.toml", "--no-config"]).is_err());
}
