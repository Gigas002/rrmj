//! The cheatsheet's lines: each with what kind of line it is and the tone of its section.
//! What it says is an asset (`assets/cheatsheet/`), read by `rrmj-assets`.

use rrmj_assets::{Cheatsheet, Part, Section, Tone};
use rrmj_i18n::t;

#[cfg(test)]
pub(crate) mod tests;

/// What a line is, which chooses its style.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    Legend,
    Title,
    Section,
    Subsection,
    YakuHead,
    Example,
    Prose,
    TableHead,
    TableRow,
    Footer,
}

/// A line of the cheatsheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheatLine {
    /// What it is.
    pub kind: LineKind,
    /// The tone of the section it is in.
    pub tone: Option<Tone>,
    /// Its text; empty between two pieces.
    pub text: String,
}

/// The lines of `sheet`: the legend, the title, the sections and the footer, a blank line
/// between two of them.
pub fn lines(sheet: &Cheatsheet) -> Vec<CheatLine> {
    let mut lines = Lines::default();
    lines.all(LineKind::Legend, &sheet.legend);
    lines.blank();
    lines.push(LineKind::Title, &sheet.title);
    lines.blank();
    for section in &sheet.sections {
        lines.tone = Some(section.tone);
        lines.section(section);
        lines.tone = None;
        lines.blank();
    }
    lines.push(LineKind::Footer, &sheet.footer);
    lines.lines
}

/// The lines so far, and the tone of the next.
#[derive(Default)]
struct Lines {
    lines: Vec<CheatLine>,
    tone: Option<Tone>,
}

impl Lines {
    fn push(&mut self, kind: LineKind, text: impl Into<String>) {
        self.lines.push(CheatLine {
            kind,
            tone: self.tone,
            text: text.into(),
        });
    }

    fn all(&mut self, kind: LineKind, texts: &[String]) {
        for text in texts {
            self.push(kind, text);
        }
    }

    fn blank(&mut self) {
        self.push(LineKind::Prose, "");
    }

    /// The section's title, then its yaku and its parts, a blank line between two of them.
    /// Text without a heading of its own is right under the title.
    fn section(&mut self, section: &Section) {
        self.push(LineKind::Section, &section.title);
        let headed = section.parts.first().is_some_and(|p| p.heading.is_some());
        if !section.yaku.is_empty() || headed {
            self.blank();
        }
        for yaku in &section.yaku {
            let (han, name) = (&yaku.han, &yaku.name);
            let head = format!("● ({han}) {name}  {}  {}", yaku.tags, yaku.note);
            self.push(LineKind::YakuHead, head);
            let example = t!("rules-example", hand = &yaku.example);
            self.push(LineKind::Example, format!("    {example}"));
        }
        for (i, part) in section.parts.iter().enumerate() {
            if i > 0 || !section.yaku.is_empty() {
                self.blank();
            }
            self.part(part);
        }
    }

    fn part(&mut self, part: &Part) {
        self.all(LineKind::Subsection, part.heading.as_slice());
        self.all(LineKind::Prose, &part.text);
        self.all(LineKind::TableHead, part.head.as_slice());
        self.all(LineKind::TableRow, &part.rows);
        self.all(LineKind::Prose, &part.note);
    }
}
