//! Every `t!` of the workspace against the English texts: a key that isn't there, or is given
//! other arguments than its text names, fails here, and so does a text nothing uses.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use rrmj_i18n::{Message, Texts};

/// The files under `dir` with `extension`, but for the folder `target`.
fn files(dir: &Path, extension: &str, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, extension, found);
        } else if path.extension().is_some_and(|e| e == extension) {
            found.push(path);
        }
    }
}

fn repository() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

/// The names of the arguments in the text after a key, up to the macro's closing
/// parenthesis.
fn arguments(text: &str) -> BTreeSet<String> {
    let (mut depth, mut quoted, mut escaped) = (0, false, false);
    let mut names = BTreeSet::new();
    for (at, c) in text.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            _ if quoted => {}
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' if depth == 0 => break,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                let rest = text[at + 1..].trim_start();
                let end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'));
                let (name, rest) = rest.split_at(end.unwrap_or(rest.len()));
                if rest.trim_start().starts_with('=') {
                    names.insert(name.to_owned());
                }
            }
            _ => {}
        }
    }
    names
}

/// Every `t!` of a text: its key and arguments.
fn uses_in(text: &str) -> Vec<(String, BTreeSet<String>)> {
    let mut uses = Vec::new();
    for (at, _) in text.match_indices("t!(") {
        if text[..at].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_') {
            continue;
        }
        let rest = text[at + 3..].trim_start().strip_prefix('"');
        if let Some((key, rest)) = rest.and_then(|rest| rest.split_once('"')) {
            uses.push((key.to_owned(), arguments(rest)));
        }
    }
    uses
}

/// Every `t!` of the crates that use this one, with the file it is in.
fn uses() -> Vec<(String, BTreeSet<String>, PathBuf)> {
    let mut sources = Vec::new();
    for entry in fs::read_dir(repository().join("crates")).unwrap() {
        let src = entry.unwrap().path().join("src");
        if src.is_dir() && !src.parent().unwrap().ends_with("rrmj-i18n") {
            files(&src, "rs", &mut sources);
        }
    }
    let of_file = |file: PathBuf| {
        let uses = uses_in(&fs::read_to_string(&file).unwrap());
        uses.into_iter()
            .map(move |(key, args)| (key, args, file.clone()))
    };
    sources.into_iter().flat_map(of_file).collect()
}

/// The repository's English texts.
fn messages() -> BTreeMap<String, Message> {
    let mut paths = Vec::new();
    files(&repository().join("assets/locales/en"), "ftl", &mut paths);
    let read = |path: &PathBuf| {
        (
            path.display().to_string(),
            fs::read_to_string(path).unwrap(),
        )
    };
    let texts: Vec<_> = paths.iter().map(read).collect();
    Texts::parse("en", &texts).unwrap().messages().clone()
}

#[test]
fn every_text_asked_for_exists_with_its_arguments() {
    let messages = messages();
    let wrong: Vec<String> = uses()
        .into_iter()
        .filter_map(|(key, args, file)| {
            let there = messages.get(&key).map(|message| &message.args);
            (there != Some(&args))
                .then(|| format!("{}: `{key}` with {args:?}, not {there:?}", file.display()))
        })
        .collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn every_text_is_asked_for() {
    let used: BTreeSet<String> = uses().into_iter().map(|(key, ..)| key).collect();
    let unused: Vec<String> = messages()
        .into_iter()
        .filter(|(key, _)| !used.contains(key))
        .map(|(key, message)| format!("{}:{}: {key}", message.origin, message.line))
        .collect();
    assert!(unused.is_empty(), "\n{}", unused.join("\n"));
}

/// The search itself, so the two tests above can't pass by finding nothing.
#[test]
fn a_use_is_found_with_its_arguments() {
    let text = r#"let a = t!("ok"); format!("t!"); t!(
        "ron", seat = f(x, y), how = if a == b { "(,z = " } else { c },
    )"#;
    let names = |names: &[&str]| names.iter().map(ToString::to_string).collect();
    let expected = [
        ("ok".to_owned(), names(&[])),
        ("ron".to_owned(), names(&["how", "seat"])),
    ];
    assert_eq!(uses_in(text), expected);
    assert!(uses().len() > 50, "the workspace uses texts");
}
