//! rrmj's use cases, shared by every frontend: what they do with the engine apart from
//! drawing it and reading input (recordings and scenarios on disk, the wording they show),
//! and the ports they inject ([`Clock`]).

pub mod clock;
pub mod error;
pub mod recordings;
pub mod scenarios;
pub mod text;

pub use clock::{Clock, ManualClock, SystemClock};
pub use error::Error;
pub use recordings::{Library, RecordingEntry};
pub use scenarios::ScenarioEntry;
