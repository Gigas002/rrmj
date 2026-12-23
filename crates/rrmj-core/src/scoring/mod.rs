//! A win's score: [`ScoringResult`], the yaku ([`Yaku`]), the win type and their labels.

pub(crate) mod limits;
mod result;

pub use result::{Payment, ScoringResult, WinType, Yaku};
