use std::rc::Rc;

use super::*;

/// The lines of the repository's cheatsheet.
pub(crate) fn repo_lines() -> Rc<[CheatLine]> {
    lines(&crate::testing::cheatsheet()).into()
}

/// The kinds of `sheet`'s lines, `.` for a blank one.
fn kinds(section: Section) -> Vec<String> {
    let sheet = Cheatsheet {
        title: "T".into(),
        legend: Vec::new(),
        footer: "F".into(),
        sections: vec![section],
    };
    let lines = lines(&sheet).into_iter().skip(3);
    lines
        .map(|line| match line.text.as_str() {
            "" => ".".into(),
            _ => format!("{:?}", line.kind),
        })
        .collect()
}

#[test]
fn a_blank_line_between_two_pieces() {
    let part = |heading: Option<&str>| Part {
        heading: heading.map(Into::into),
        text: vec!["text".into()],
        ..Part::default()
    };
    let section = |parts| Section {
        title: "S".into(),
        tone: Tone::Dora,
        yaku: Vec::new(),
        parts,
    };
    let plain = ["Section", "Prose", ".", "Footer"];
    assert_eq!(kinds(section(vec![part(None)])), plain);
    let headed = [
        "Section",
        ".",
        "Subsection",
        "Prose",
        ".",
        "Prose",
        ".",
        "Footer",
    ];
    assert_eq!(kinds(section(vec![part(Some("H")), part(None)])), headed);
}

#[test]
fn cheatsheet_has_substantial_content() {
    assert!(repo_lines().len() > 120);
}

#[test]
fn every_yaku_has_example_combination() {
    let lines = repo_lines();
    let mut saw_yaku = false;
    for window in lines.windows(2) {
        if window[0].kind == LineKind::YakuHead {
            saw_yaku = true;
            assert!(
                window[1].kind == LineKind::Example && window[1].text.starts_with("    ex:"),
                "yaku {:?} missing example line",
                window[0].text
            );
        }
    }
    assert!(saw_yaku, "expected at least one yaku row");
}

#[test]
fn includes_cheatsheet_sections_from_reference_image() {
    let text = repo_lines()
        .iter()
        .map(|l| l.text.clone())
        .collect::<Vec<_>>()
        .join("\n");
    for section in [
        "CLOSED HAND REQUIRED",
        "RIICHI & WIN TIMING",
        "YAKUMAN",
        "SCORING — HOW TO CALCULATE",
        "POINT TABLE — DEALER",
        "TILES",
    ] {
        assert!(text.contains(section), "missing section {section}");
    }
}
