//! The pending seat's decision timer, on the clock the frontend gives.

use std::time::Duration;

use rrmj_core::state::HandPhase;

use crate::decision::{SeatTimer, TimerKind};

/// The seat and phase a deadline was set for: a new one restarts the timer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Anchor {
    seat: usize,
    phase: HandPhase,
}

/// The deadline of whoever must act.
#[derive(Debug, Default)]
pub(super) struct DecisionTimer {
    anchor: Option<Anchor>,
    deadline: Option<Duration>,
    limit_ms: u64,
}

impl DecisionTimer {
    /// Stops the timer; the next [`sync`](Self::sync) starts it in full.
    pub(super) fn reset(&mut self) {
        *self = Self::default();
    }

    /// Starts the timer for `seat` in `phase` at `now`, unless it already runs for them: the
    /// turn limit while discarding, the response limit while answering, none otherwise.
    pub(super) fn sync(
        &mut self,
        seat: usize,
        phase: HandPhase,
        turn_timer_ms: u64,
        response_timer_ms: u64,
        now: Duration,
    ) {
        let anchor = Anchor { seat, phase };
        if self.anchor == Some(anchor) {
            return;
        }
        self.anchor = Some(anchor);
        self.limit_ms = match phase {
            HandPhase::Discard => turn_timer_ms,
            HandPhase::Reaction => response_timer_ms,
            HandPhase::Draw | HandPhase::Ended => 0,
        };
        self.deadline = (self.limit_ms > 0).then(|| now + Duration::from_millis(self.limit_ms));
    }

    /// Time left at `now`, while the timer runs.
    pub(super) fn remaining_ms(&self, now: Duration) -> Option<u64> {
        let remaining = self.deadline?.saturating_sub(now);
        Some(
            u64::try_from(remaining.as_millis())
                .unwrap_or(u64::MAX)
                .min(self.limit_ms),
        )
    }

    /// Whether the time is up at `now`.
    pub(super) fn is_expired(&self, now: Duration) -> bool {
        self.deadline.is_some_and(|deadline| now >= deadline)
    }

    /// The timer as a frontend shows it.
    pub(super) fn seat_timer(&self, kind: TimerKind, now: Duration) -> Option<SeatTimer> {
        Some(SeatTimer {
            kind,
            remaining_ms: self.remaining_ms(now)?,
            total_ms: self.limit_ms,
        })
    }
}
