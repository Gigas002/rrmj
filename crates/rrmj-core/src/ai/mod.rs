//! The CPU agents: easy, medium and hard, and [`GameSetup`] to seat them (the `ai`
//! feature).

mod common;
mod config;
mod defense;
mod easy;
mod efficiency;
mod hard;
mod medium;
mod setup;
mod shanten;
mod strategy;
mod yaku_path;

#[cfg(test)]
mod tests;

pub use config::{AiConfig, Difficulty};
pub use easy::EasyAgent;
pub use hard::HardAgent;
pub use medium::MediumAgent;
pub use setup::{CpuAgent, GameSetup, SeatAgent};
