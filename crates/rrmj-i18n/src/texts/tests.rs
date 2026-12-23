use std::collections::BTreeSet;

use super::*;
use crate::Arg;

fn parse(text: &str) -> Result<Texts, Error> {
    Texts::parse("en", &[("a.ftl", text)])
}

fn names(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(ToString::to_string).collect()
}

#[test]
fn a_message_with_and_without_arguments() {
    let texts = parse("ok = OK\nron = Ron from { $seat }\n").unwrap();
    assert_eq!(texts.language(), "en");
    assert_eq!(texts.plain("ok"), Some("OK"));
    let seat = [("seat", "West".value())];
    assert_eq!(texts.with("ron", &seat).unwrap(), "Ron from West");
    assert_eq!(texts.plain("ron"), None, "it needs its argument");
    assert_eq!(texts.plain("nope"), None);
    assert_eq!(texts.with("nope", &seat), None);
}

#[test]
fn an_argument_not_given_shows_its_name() {
    let texts = parse("ron = Ron from { $seat }\n").unwrap();
    assert_eq!(texts.with("ron", &[]).unwrap(), "Ron from {$seat}");
}

#[test]
fn a_number_chooses_the_plural_and_has_no_separators() {
    let text = "waits = { $count ->\n    [one] 1 wait\n   *[other] { $count } waits\n}\n";
    let texts = parse(text).unwrap();
    let count = |n: i32| texts.with("waits", &[("count", n.value())]).unwrap();
    assert_eq!(count(1), "1 wait");
    assert_eq!(count(25_000), "25000 waits");
    assert_eq!(count(-1500), "-1500 waits");
}

#[test]
fn the_arguments_of_every_message() {
    let text = "# a = $comment\na = { $x } and { $y-z }\nb =\n    { $n ->\n        [one] { $m }\n       *[other] none\n    }\n-term = $no\nc = 5\n";
    let texts = parse(text).unwrap();
    let expected = [
        ("a", 2, names(&["x", "y-z"])),
        ("b", 3, names(&["m", "n"])),
        ("c", 9, names(&[])),
    ];
    let found: Vec<_> = texts
        .messages()
        .iter()
        .map(|(key, message)| (key.as_str(), message.line, message.args.clone()))
        .collect();
    assert_eq!(found, expected);
}

#[test]
fn a_message_missing_is_the_fallbacks() {
    let english = parse("ok = OK\nhi = Hi { $name }\n").unwrap();
    let german = Texts::parse("de", &[("de.ftl", "ok = Gut\n")]).unwrap();
    let texts = german.with_fallback(english);
    assert_eq!(texts.plain("ok"), Some("Gut"));
    let name = [("name", "Aki".value())];
    assert_eq!(texts.with("hi", &name).unwrap(), "Hi Aki");
    assert_eq!(texts.messages().len(), 1, "its own messages only");
}

#[test]
fn an_error_names_the_file_and_the_line_or_key() {
    let error = |text: &str| parse(text).unwrap_err().to_string();
    let syntax = error("ok = OK\nbad = { $x\nnext = N\n");
    assert!(syntax.starts_with("a.ftl: line "), "{syntax}");
    assert_eq!(
        error("a = 1\na = 2\n"),
        "a.ftl: line 2: `a` is defined twice"
    );
    assert_eq!(
        error("a =\n    .title = T\n"),
        "a.ftl: line 1: `a`: it has no text"
    );
    let unknown = error("a = { nope }\n");
    assert!(unknown.starts_with("a.ftl: line 1: `a`: "), "{unknown}");
    let other = Texts::parse("en", &[("a.ftl", "a = 1\n"), ("b.ftl", "a = 2\n")]);
    let other = other.unwrap_err().to_string();
    assert_eq!(other, "b.ftl: line 1: `a` is defined twice");
    let none: [(&str, &str); 0] = [];
    let language = Texts::parse("../en", &none).unwrap_err();
    assert!(language.to_string().contains("`../en`"), "{language}");
}

/// Text that isn't Fluent is an error, never a panic, whatever the bytes.
#[test]
fn no_text_panics() {
    for text in [
        "",
        "=",
        "é = 1\n{ é",
        "a = {\u{0}",
        "}\n$",
        "a = { \"é\n",
        "\r\n=\r\na=\r\n",
    ] {
        let _ = parse(text);
    }
}
