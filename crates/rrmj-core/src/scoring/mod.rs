//! A win's score: [`ScoringResult`], the yaku ([`Yaku`]), the win type and their labels.

pub(crate) mod limits;
mod result;

pub use limits::limit_band_label;
pub use result::{Payment, ScoreDelta, ScoringResult, WinType, Yaku};
