//! One hand, as a state machine: its phases, the legal actions, calls and reactions,
//! furiten, wins and draws.

mod abortive;
mod calls;
mod end_reason;
mod hand_state;
mod reaction;
mod win;

#[cfg(test)]
mod tests;

pub use calls::CallKind;
pub use end_reason::HandEndReason;
pub use hand_state::{HandPhase, HandState, SEAT_COUNT};
#[cfg(feature = "serde")]
pub use reaction::{ReactionKind, ReactionState};

/// The seat after `seat`, in turn order.
pub fn next_seat(seat: usize) -> usize {
    debug_assert!(seat < SEAT_COUNT);
    (seat + 1) % SEAT_COUNT
}
