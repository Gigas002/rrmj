//! The texts a player reads, in [Fluent](https://projectfluent.org), one language at a time
//! with English behind it.
//!
//! A program builds its language's [`Texts`] from the files of `assets/locales/` (found and
//! read by `rrmj-assets`; nothing here does IO), [`install`]s them once at the start, and
//! from then on [`t!`] gives a message by its key.
//!
//! ```
//! use rrmj_i18n::{Texts, install, t};
//!
//! let english = "resume = Resume\nstep = { $count ->\n    [one] 1 step\n   *[other] { $count } steps\n}\n";
//! install(Texts::parse("en", &[("en.ftl", english)])?);
//! assert_eq!(t!("resume"), "Resume");
//! assert_eq!(t!("step", count = 3), "3 steps");
//! // A key without a text shows itself, so it is seen and fixed, never silently blank.
//! assert_eq!(t!("no-such-text"), "no-such-text");
//! # Ok::<(), rrmj_i18n::Error>(())
//! ```

mod arg;
mod error;
mod texts;

use std::sync::OnceLock;

pub use arg::{Arg, Value};
pub use error::Error;
pub use texts::{Message, Texts};

/// The language every text is written in first, and every other one's fallback.
pub const SOURCE_LANGUAGE: &str = "en";

static TEXTS: OnceLock<Texts> = OnceLock::new();

/// Makes `texts` the ones [`t!`] reads, for the rest of the program: the first call counts,
/// a later one changes nothing (views hold on to the texts they were given).
pub fn install(texts: Texts) {
    let _ = TEXTS.set(texts);
}

/// The texts installed, if any.
fn installed() -> Option<&'static Texts> {
    #[cfg(feature = "repo-texts")]
    return Some(TEXTS.get_or_init(texts::of_the_repository));
    #[cfg(not(feature = "repo-texts"))]
    TEXTS.get()
}

/// The message `key`, which takes no arguments; the key itself if there is none. Use [`t!`].
pub fn text(key: &'static str) -> &'static str {
    installed()
        .and_then(|texts| texts.plain(key))
        .unwrap_or(key)
}

/// The message `key` with its arguments; the key itself if there is none. Use [`t!`].
pub fn text_with(key: &str, args: &[(&'static str, Value<'_>)]) -> String {
    installed()
        .and_then(|texts| texts.with(key, args))
        .unwrap_or_else(|| key.to_owned())
}

/// A text by its key, which must be a literal: `t!("resume")` is a `&'static str`,
/// `t!("step", count = 3)` fills in its arguments and gives a `String`.
#[macro_export]
macro_rules! t {
    ($key:literal $(,)?) => {
        $crate::text($key)
    };
    ($key:literal, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::text_with($key, &[$((stringify!($name), $crate::Arg::value(&$value))),+])
    };
}

#[cfg(test)]
mod tests;
