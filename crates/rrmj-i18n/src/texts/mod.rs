//! One language's messages, read from its Fluent files and checked.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};

use crate::{Error, Value};

#[cfg(test)]
mod tests;

/// A message as its file has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    /// The file it is in.
    pub origin: String,
    /// Its line there, from 1.
    pub line: usize,
    /// The names of the arguments it takes.
    pub args: BTreeSet<String>,
}

/// The messages of one language, and the language behind it for those it lacks.
pub struct Texts {
    language: String,
    bundle: FluentBundle<FluentResource>,
    /// By key.
    messages: BTreeMap<String, Message>,
    /// Those without arguments, written out: views ask for them on every frame.
    plain: HashMap<String, String>,
    fallback: Option<Box<Texts>>,
}

impl fmt::Debug for Texts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Texts")
            .field("language", &self.language)
            .field("messages", &self.messages.len())
            .field("fallback", &self.fallback)
            .finish()
    }
}

impl Texts {
    /// Reads `language`'s files, each with its name for errors, and checks that every
    /// message can be written out.
    ///
    /// # Errors
    ///
    /// [`Error::Language`] for a name that is no language, [`Error::Syntax`] for a file that
    /// isn't Fluent, [`Error::Duplicate`] for a key defined twice, [`Error::Message`] for a
    /// message without a text or naming a message that isn't there.
    pub fn parse<O, T>(language: &str, files: &[(O, T)]) -> Result<Self, Error>
    where
        O: AsRef<str>,
        T: AsRef<str>,
    {
        let id = language
            .parse()
            .map_err(|_| Error::Language(language.to_owned()))?;
        let mut bundle = FluentBundle::new_concurrent(vec![id]);
        // The marks around an argument are for mixed writing directions; a terminal shows
        // them as boxes.
        bundle.set_use_isolating(false);
        let mut messages: BTreeMap<String, Message> = BTreeMap::new();
        for (origin, text) in files {
            let (origin, text) = (origin.as_ref(), text.as_ref());
            for (key, line, args) in scan(text) {
                let origin = origin.to_owned();
                if messages.contains_key(key) {
                    let key = key.to_owned();
                    return Err(Error::Duplicate { origin, line, key });
                }
                messages.insert(key.to_owned(), Message { origin, line, args });
            }
            let resource = FluentResource::try_new(text.to_owned()).map_err(|(_, errors)| {
                let first = errors.first();
                let start = first.map_or(0, |error| error.pos.start.min(text.len()));
                Error::Syntax {
                    origin: origin.to_owned(),
                    line: text.as_bytes()[..start]
                        .iter()
                        .filter(|&&b| b == b'\n')
                        .count()
                        + 1,
                    detail: first.map_or_else(String::new, |error| error.kind.to_string()),
                }
            })?;
            // Only a term can still be there twice; the first one stays.
            let _ = bundle.add_resource(resource);
        }
        let mut texts = Self {
            language: language.to_owned(),
            bundle,
            messages,
            plain: HashMap::new(),
            fallback: None,
        };
        let mut plain = HashMap::new();
        for (key, message) in &texts.messages {
            let args = message.args.iter();
            let sample = args.map(|name| (name.as_str(), FluentValue::from("1")));
            let sample = FluentArgs::from_iter(sample);
            let text = texts.write(key, &sample).map_err(|detail| Error::Message {
                origin: message.origin.clone(),
                line: message.line,
                key: key.clone(),
                detail,
            })?;
            if message.args.is_empty() {
                plain.insert(key.clone(), text);
            }
        }
        texts.plain = plain;
        Ok(texts)
    }

    /// These texts with `fallback` behind them: a message they lack is the fallback's, so a
    /// translation in progress shows English for the rest.
    #[must_use]
    pub fn with_fallback(mut self, fallback: Self) -> Self {
        self.fallback = Some(Box::new(fallback));
        self
    }

    /// The language's name, as given: `en`.
    pub fn language(&self) -> &str {
        &self.language
    }

    /// The language's own messages (not its fallback's), by key.
    pub fn messages(&self) -> &BTreeMap<String, Message> {
        &self.messages
    }

    /// The message `key`, if there is one without arguments.
    pub fn plain(&self, key: &str) -> Option<&str> {
        match &self.fallback {
            _ if self.messages.contains_key(key) => self.plain.get(key).map(String::as_str),
            Some(fallback) => fallback.plain(key),
            None => None,
        }
    }

    /// The message `key` with `args`, if there is one. An argument it names and isn't given
    /// shows as `{$name}`.
    pub fn with(&self, key: &str, args: &[(&'static str, Value<'_>)]) -> Option<String> {
        if !self.messages.contains_key(key) {
            return self.fallback.as_ref()?.with(key, args);
        }
        let pattern = self.bundle.get_message(key)?.value()?;
        let args = args.iter().map(|(name, value)| (*name, value.clone()));
        let args = FluentArgs::from_iter(args);
        let text = self
            .bundle
            .format_pattern(pattern, Some(&args), &mut Vec::new());
        Some(text.into_owned())
    }

    /// The message `key` with `args`, or what is wrong with it.
    fn write(&self, key: &str, args: &FluentArgs<'_>) -> Result<String, String> {
        let message = self.bundle.get_message(key);
        let pattern = message
            .and_then(|message| message.value())
            .ok_or("it has no text")?;
        let mut errors = Vec::new();
        let text = self.bundle.format_pattern(pattern, Some(args), &mut errors);
        match errors.first() {
            None => Ok(text.into_owned()),
            Some(error) => Err(error.to_string()),
        }
    }
}

/// The messages of a Fluent file: the key, the line and the arguments each one names. A
/// message starts at the start of a line with its key and `=`, and everything else of it is
/// indented.
fn scan(text: &str) -> Vec<(&str, usize, BTreeSet<String>)> {
    let mut found: Vec<(&str, usize, BTreeSet<String>)> = Vec::new();
    let mut in_message = false;
    for (line, number) in text.lines().zip(1..) {
        if line.starts_with(|c: char| !c.is_whitespace() && c != '}') {
            let key = line.split_once('=').map(|(key, _)| key.trim_end());
            let key = key.filter(|key| key.starts_with(|c: char| c.is_ascii_alphabetic()));
            in_message = key.is_some();
            found.extend(key.map(|key| (key, number, BTreeSet::new())));
        }
        if let Some((_, _, args)) = found.last_mut().filter(|_| in_message) {
            let names = line.split('$').skip(1).map(|rest| {
                let end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || "_-".contains(c)));
                rest[..end.unwrap_or(rest.len())].to_owned()
            });
            args.extend(names.filter(|name| !name.is_empty()));
        }
    }
    found
}

/// The English texts of the repository, for the tests of the crates that use them.
#[cfg(feature = "repo-texts")]
pub(crate) fn of_the_repository() -> Texts {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/locales/en");
    let mut files: Vec<(String, String)> = std::fs::read_dir(dir)
        .expect("the repository has assets/locales/en")
        .map(|entry| entry.expect("assets/locales/en can be listed").path())
        .map(|path| {
            let text = std::fs::read_to_string(&path).expect("a Fluent file can be read");
            (path.display().to_string(), text)
        })
        .collect();
    files.sort();
    Texts::parse(crate::SOURCE_LANGUAGE, &files).unwrap_or_else(|err| panic!("{err}"))
}
