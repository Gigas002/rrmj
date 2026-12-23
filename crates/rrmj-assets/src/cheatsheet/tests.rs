use super::*;

#[test]
fn everything_optional_may_be_left_out() {
    let text = "title = \"T\"\nfooter = \"F\"\n[[section]]\ntitle = \"S\"\ntone = \"dora\"\n\
                [[section.part]]\nrows = [\"a │ b\"]\n";
    let sheet = parse("en.toml".as_ref(), text).unwrap();
    assert!(sheet.legend.is_empty());
    let section = &sheet.sections[0];
    assert_eq!((section.tone, section.yaku.len()), (Tone::Dora, 0));
    assert_eq!(section.parts[0].rows, ["a │ b"]);
    assert_eq!(section.parts[0].heading, None);
}

#[test]
fn a_mistake_names_the_file_and_the_line() {
    let start = "title = \"T\"\nfooter = \"F\"\n[[section]]\ntitle = \"S\"\n";
    for (wrong, line, said) in [
        ("tone = \"blue\"\n", 5, "blue"),
        ("tone = \"dora\"\ncolour = \"red\"\n", 6, "colour"),
        ("tone = \"dora\"\nyaku = [\n", 6, ""),
    ] {
        let error = parse("de.toml".as_ref(), &format!("{start}{wrong}")).unwrap_err();
        let error = error.to_string();
        let place = format!("de.toml: line {line}: ");
        assert!(error.starts_with(&place) && error.contains(said), "{error}");
        assert_eq!(error.lines().count(), 1, "{error}");
    }
}
