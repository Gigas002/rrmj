//! A match in play: the engine's game with its agents, the CPU seats paced and the decision
//! timers run on the clock the frontend gives, the actions a seat takes, and its recording
//! (saved on request, written once more when the match ends).

use std::path::{Path, PathBuf};
use std::thread::JoinHandle;
use std::time::Duration;

use rrmj_core::action::Action;
use rrmj_core::agent::PlayerSlot;
use rrmj_core::ai::{GameSetup, SeatAgent};
use rrmj_core::event::Event;
use rrmj_core::game::Game;
use rrmj_core::replay::{GameRecording, RecordingMeta};
use rrmj_core::rules::RulesConfig;
use rrmj_core::state::{HandEndReason, HandPhase};

use crate::decision::{ActionMenu, SeatTimer, TimerKind, forced_action, timeout_action};
use crate::error::Error;
use crate::prefs::Timers;
use crate::recordings::{self, Library};
use crate::resume::ResumeSetup;
use crate::setup::MatchSetup;

#[cfg(test)]
mod tests;
mod timer;

use timer::DecisionTimer;

/// Where a match's recording goes, and what it carries over from the file it came from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Identity {
    recording_id: Option<String>,
    meta: Option<RecordingMeta>,
    save_path: Option<PathBuf>,
}

/// A match in play.
pub struct Match {
    game: Game,
    agents: [SeatAgent; 4],
    setup: GameSetup,
    human_seat: usize,
    timers: Timers,
    identity: Identity,
    /// Events in the game when it was last saved or loaded.
    saved_event_count: Option<usize>,
    /// No CPU steps before this time.
    cpu_wait_until: Option<Duration>,
    decision: DecisionTimer,
}

impl std::fmt::Debug for Match {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Match")
            .field("seed", &self.game.seed())
            .field("events", &self.game.events().len())
            .field("human_seat", &self.human_seat)
            .field("timers", &self.timers)
            .finish_non_exhaustive()
    }
}

/// Whether `event` ends its hand.
fn ends_hand(event: &Event) -> bool {
    matches!(
        event,
        Event::Won { .. } | Event::ExhaustiveDraw { .. } | Event::AbortiveDraw { .. }
    )
}

impl Match {
    /// A new match with these seats and rules, its wall and agents from `seed`.
    ///
    /// # Errors
    ///
    /// The engine's, when the rules are invalid.
    pub fn new(
        setup: &MatchSetup,
        rules: RulesConfig,
        seed: u64,
    ) -> Result<Self, rrmj_core::Error> {
        let game_setup = setup.to_game_setup(seed);
        let game = Game::new(rules, seed)?;
        Ok(Self::with(
            game,
            game_setup,
            setup.human_seat,
            setup.timers,
            Identity {
                recording_id: Some(format!("match-{seed}")),
                ..Identity::default()
            },
            None,
        ))
    }

    /// The saved match `resume` describes, saved back to the file it came from.
    ///
    /// # Errors
    ///
    /// The engine's, when the recording can't be restored.
    pub fn resume_save(resume: ResumeSetup) -> Result<Self, rrmj_core::Error> {
        let identity = Identity {
            recording_id: Some(resume.entry.recording_id.clone()),
            meta: Some(resume.recording.meta.clone()),
            save_path: Some(resume.entry.path.clone()),
        };
        Self::restore(resume, identity)
    }

    /// The scenario `resume` describes, as a new match saved under the scenario's id.
    ///
    /// # Errors
    ///
    /// The engine's, when the recording can't be restored.
    pub fn start_scenario(resume: ResumeSetup) -> Result<Self, rrmj_core::Error> {
        let meta = resume.recording.meta.clone();
        let identity = Identity {
            recording_id: meta
                .recording_id
                .clone()
                .or_else(|| Some(format!("scenario-{}", resume.recording.seed))),
            meta: Some(meta),
            save_path: None,
        };
        Self::restore(resume, identity)
    }

    /// A recording played from where it stops, with the human in `human_seat`, saved as a
    /// new match (the debug scenarios).
    ///
    /// # Errors
    ///
    /// The engine's, when the recording can't be restored.
    pub fn from_recording(
        recording: &GameRecording,
        human_seat: usize,
        timers: Timers,
    ) -> Result<Self, rrmj_core::Error> {
        let game = recording.restore()?;
        let setup = recording.game_setup().with_human_seat(human_seat);
        let events = game.events().len();
        Ok(Self::with(
            game,
            setup,
            human_seat,
            timers,
            Identity::default(),
            Some(events),
        ))
    }

    fn restore(resume: ResumeSetup, identity: Identity) -> Result<Self, rrmj_core::Error> {
        let game = resume.recording.restore()?;
        let events = game.events().len();
        Ok(Self::with(
            game,
            resume.game_setup(),
            resume.selected_seat,
            resume.timers,
            identity,
            Some(events),
        ))
    }

    fn with(
        game: Game,
        setup: GameSetup,
        human_seat: usize,
        timers: Timers,
        identity: Identity,
        saved_event_count: Option<usize>,
    ) -> Self {
        let agents = setup.build_agents(game.seed());
        Self {
            game,
            agents,
            setup,
            human_seat,
            timers,
            identity,
            saved_event_count,
            cpu_wait_until: None,
            decision: DecisionTimer::default(),
        }
    }

    /// The engine's game.
    pub fn game(&self) -> &Game {
        &self.game
    }

    /// The human's seat.
    pub fn human_seat(&self) -> usize {
        self.human_seat
    }

    /// The match's pacing.
    pub fn timers(&self) -> Timers {
        self.timers
    }

    /// Whether the seat to act is the human's.
    pub fn is_human_turn(&self) -> bool {
        self.game
            .pending_seat()
            .is_some_and(|seat| self.setup.slots[seat] == PlayerSlot::Human)
    }

    /// The pending seat's legal actions, grouped; empty when no one is to act.
    pub fn action_menu(&self) -> ActionMenu {
        self.game
            .pending_seat()
            .map(|seat| ActionMenu::from_legal(&self.game.hand().legal_actions_for(seat)))
            .unwrap_or_default()
    }

    /// Runs the CPU seats that are to act, one step at a time, until a human is to act, a
    /// hand or the match ends, or (with a CPU delay) after one step; then waits the delay.
    /// Returns every event that happened.
    ///
    /// # Errors
    ///
    /// The engine's, when an agent's action is refused.
    pub fn step_cpus(&mut self, now: Duration) -> Result<Vec<Event>, rrmj_core::Error> {
        let mut events = Vec::new();
        if let Some(until) = self.cpu_wait_until {
            if now < until {
                return Ok(events);
            }
            self.cpu_wait_until = None;
        }
        while let Some(seat) = self.game.pending_seat() {
            if self.setup.slots[seat] != PlayerSlot::Cpu {
                break;
            }
            let Some(step) = self.game.step(&mut self.agents)? else {
                break;
            };
            let hand_ended = step.events.iter().any(ends_hand);
            events.extend(step.events);
            if hand_ended || self.game.is_ended() {
                break;
            }
            if self.timers.cpu_step_delay_ms > 0 {
                self.cpu_wait_until =
                    Some(now + Duration::from_millis(self.timers.cpu_step_delay_ms));
                break;
            }
        }
        Ok(events)
    }

    /// Runs the pending seat's decision timer: acts at once when there is nothing to decide
    /// (a draw, a pass-only answer, a human's only legal discard), and takes the timed-out
    /// action when the time is up. Returns the events that happened.
    ///
    /// # Errors
    ///
    /// The engine's, when the action is refused.
    pub fn run_decision(&mut self, now: Duration) -> Result<Vec<Event>, rrmj_core::Error> {
        let Some(seat) = self.game.pending_seat() else {
            self.decision.reset();
            return Ok(Vec::new());
        };
        let phase = self.game.hand().phase();
        let legal = self.game.hand().legal_actions_for(seat);
        let menu = ActionMenu::from_legal(&legal);

        // CPU discards keep their pacing.
        if let Some(action) = forced_action(&legal, phase, &menu)
            && (phase != HandPhase::Discard || self.is_human_turn())
        {
            return self.act(seat, action);
        }

        self.decision.sync(
            seat,
            phase,
            self.timers.turn_timer_ms,
            self.timers.response_timer_ms,
            now,
        );
        if !self.decision.is_expired(now) {
            return Ok(Vec::new());
        }

        let drawn = self.game.hand().last_drawn_tile();
        let Some(action) = timeout_action(&legal, phase, &menu, drawn) else {
            return Ok(Vec::new());
        };
        if !self.is_human_turn() {
            // A CPU out of time asks its agent first.
            self.cpu_wait_until = None;
            if let Some(step) = self.game.step(&mut self.agents)? {
                self.decision.reset();
                return Ok(step.events);
            }
        }
        self.act(seat, action)
    }

    /// Stops the decision timer, while the table is covered; it starts again in full.
    pub fn hold(&mut self) {
        self.decision.reset();
    }

    /// The pending seat takes `action`.
    ///
    /// # Errors
    ///
    /// The engine's, when no seat is to act or the action is not legal.
    pub fn act_pending(&mut self, action: Action) -> Result<Vec<Event>, rrmj_core::Error> {
        let seat = self
            .game
            .pending_seat()
            .ok_or(rrmj_core::Error::GameEnded)?;
        self.act(seat, action)
    }

    fn act(&mut self, seat: usize, action: Action) -> Result<Vec<Event>, rrmj_core::Error> {
        let events = self.game.apply_action(seat, action)?;
        self.decision.reset();
        Ok(events)
    }

    /// The pending decision's timer, while it runs.
    pub fn decision_timer(&self, kind: TimerKind, now: Duration) -> Option<SeatTimer> {
        self.decision.seat_timer(kind, now)
    }

    /// A loaded game that stopped where nobody can act moves on: a hand that had already
    /// ended (a scenario saved at its end) is finished. Returns why it ended and the events
    /// that finishing it made; `None` when there was nothing to settle.
    ///
    /// # Errors
    ///
    /// The engine's.
    pub fn settle(&mut self) -> Result<Option<(HandEndReason, Vec<Event>)>, rrmj_core::Error> {
        if self.game.is_ended() || !self.game.hand().is_ended() {
            return Ok(None);
        }
        let Some(reason) = self.game.hand().end_reason() else {
            return Ok(None);
        };
        let events = self.game.finish_restored_hand()?;
        Ok(Some((reason, events)))
    }

    /// Whether the match runs with progress no save holds.
    pub fn has_unsaved_progress(&self) -> bool {
        !self.game.is_ended() && Some(self.game.events().len()) != self.saved_event_count
    }

    /// Where a save goes unless the player names another file: the file it was loaded from
    /// or last saved to, else `match-<seed>` in `library`.
    pub fn default_save_path(&self, library: &Library) -> PathBuf {
        self.identity
            .save_path
            .clone()
            .unwrap_or_else(|| library.path_for(&format!("match-{}", self.game.seed())))
    }

    /// The match as a recording now; `timestamp` dates it (and its creation, the first time).
    pub fn capture(&self, timestamp: &str) -> GameRecording {
        let mut meta = self.identity.meta.clone().unwrap_or_default();
        meta.recording_id = Some(
            self.identity
                .recording_id
                .clone()
                .unwrap_or_else(|| format!("match-{}", self.game.seed())),
        );
        meta.updated_at = Some(timestamp.to_owned());
        meta.client_version = Some(format!("rrmj {}", rrmj_core::VERSION));
        if meta.created_at.is_none() {
            meta.created_at = Some(timestamp.to_owned());
        }
        GameRecording::capture(
            &self.game,
            &self.setup,
            self.human_seat,
            self.timers.cpu_step_delay_ms,
            self.timers.turn_timer_ms,
            self.timers.response_timer_ms,
            meta,
        )
    }

    /// Saves the match to `path`, which later saves and the finished replay reuse.
    ///
    /// # Errors
    ///
    /// [`Error::Write`] naming the file or directory.
    pub fn save(&mut self, path: &Path, timestamp: &str) -> Result<(), Error> {
        let recording = self.capture(timestamp);
        recordings::write(path, &recording)?;
        self.saved_event_count = Some(self.game.events().len());
        self.identity.recording_id = recording.meta.recording_id.clone().or_else(|| {
            path.file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
        });
        self.identity.meta = Some(recording.meta);
        self.identity.save_path = Some(path.to_path_buf());
        Ok(())
    }

    /// Once the match has ended: writes its replay in the background, over its save if it
    /// has one, else as `<id>` in `library` under a name no file has yet, and forgets where
    /// it was saved. Returns the
    /// write's handle; `None` before the end, or when serializing failed (logged).
    pub fn write_replay(
        &mut self,
        library: &Library,
        timestamp: &str,
    ) -> Option<JoinHandle<Result<(), Error>>> {
        if !self.game.is_ended() {
            return None;
        }
        let recording = self.capture(timestamp);
        let id = recording
            .meta
            .recording_id
            .clone()
            .unwrap_or_else(|| format!("match-{}", self.game.seed()));
        let path = self
            .identity
            .save_path
            .clone()
            .unwrap_or_else(|| library.unused_path_for(&id));
        self.identity = Identity::default();
        match recordings::write_in_background(path, &recording) {
            Ok(handle) => Some(handle),
            Err(err) => {
                tracing::warn!("{err}");
                None
            }
        }
    }
}
