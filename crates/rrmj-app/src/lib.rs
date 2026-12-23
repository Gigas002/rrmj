//! rrmj's use cases, shared by every frontend: what they do with the engine apart from
//! drawing it and reading input (recordings and scenarios on disk, setting up, resuming and
//! running a match, a seat's decision, the wording they show), and the ports they inject
//! ([`Clock`]).

pub mod clock;
pub mod decision;
pub mod error;
pub mod files;
pub mod playback;
pub mod prefs;
pub mod recordings;
pub mod resume;
pub mod scenarios;
pub mod session;
pub mod setup;
pub mod text;

pub use clock::{Clock, ManualClock, SystemClock};
pub use decision::{ActionMenu, SeatTimer, TimerKind};
pub use error::Error;
pub use playback::Playback;
pub use prefs::Timers;
pub use recordings::{Library, RecordingEntry};
pub use resume::ResumeSetup;
pub use scenarios::ScenarioEntry;
pub use session::Match;
pub use setup::MatchSetup;
