//! Riichi mahjong rules engine.
//!
//! A [`Game`] says whose decision it waits for and what they may do; applying an action
//! returns the events it caused. One hand, every seat taking a win and otherwise the first
//! action offered:
//!
//! ```
//! use rrmj_core::{Action, Event, Game, RulesConfig};
//!
//! # fn main() -> Result<(), rrmj_core::Error> {
//! let mut game = Game::new(RulesConfig::standard(), 7)?;
//! while game.hand_index() == 0 && !game.is_ended() {
//!     let Some(seat) = game.pending_seat() else { break };
//!     let legal = game.pending_legal_actions();
//!     let win = legal.iter().find(|a| matches!(a, Action::Tsumo | Action::Ron));
//!     game.apply_action(seat, *win.unwrap_or(&legal[0]))?;
//! }
//! let drawn = game.events().iter().filter(|e| matches!(e, Event::Drawn { .. }));
//! assert!(drawn.count() > 0);
//! # Ok(())
//! # }
//! ```

/// The engine's version, from its `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod action;
pub mod agent;
#[cfg(feature = "ai")]
pub mod ai;
pub mod error;
pub mod event;
pub mod game;
pub mod hand;
pub mod replay;
pub mod rules;
pub mod scoring;
pub mod state;
pub mod tile;
pub mod wall;

pub use action::{Action, KanIntent};
pub use agent::{
    Agent, FnAgent, PendingCall, PlayerSlot, PlayerView, SeatView, TurnContext, TurnFocus,
};
#[cfg(feature = "ai")]
pub use ai::{
    AiConfig, CpuAgent, Difficulty, EasyAgent, GameSetup, HardAgent, MediumAgent, SeatAgent,
};
pub use error::Error;
pub use event::Event;
pub use game::{AbortiveDrawKind, Game, GameLength, GamePhase, HandOutcome, RoundWind, StepResult};
pub use hand::{Concealed, Hand, KanForm, Meld, MeldKind};
#[cfg(feature = "serde")]
pub use replay::{
    FORMAT_VERSION, GameRecording, GameStatus, HandSnapshot, PlayerSetup, RecordingMeta,
    RecordingPlayer,
};
pub use replay::{GameSnapshot, Replay};
pub use rules::{
    PathDecomposition, Recommendation, RulesConfig, RulesProfile, RulesProfileId, RulesRegistry,
    WinContext, WinTimingFlags, dora_tile, is_hand_dora, recommendations, sort_recommendations,
};
pub use scoring::{Limit, ScoringResult, WinType, Yaku};
pub use state::{HandPhase, HandState, SEAT_COUNT};
pub use tile::{Tile, TileIdentity, TileKind, standard_set};
pub use wall::{DealResult, Wall};
