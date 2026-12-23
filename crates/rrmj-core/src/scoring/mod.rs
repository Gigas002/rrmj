//! A win's score: [`ScoringResult`], the yaku ([`Yaku`]), the win type and the
//! limits ([`Limit`]). How they are worded is the frontends' (`rrmj-app`).

pub(crate) mod limits;
mod result;

pub use limits::Limit;
pub use result::{Payment, ScoringResult, WinType, Yaku};
