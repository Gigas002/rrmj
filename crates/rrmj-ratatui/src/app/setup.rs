use rrmj_app::{MatchSetup, Timers};
use rrmj_core::ai::Difficulty;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupField {
    SeatType(usize),
    SeatDifficulty(usize),
    HumanSeat,
    CpuStepDelay,
    TurnTimer,
    ResponseTimer,
    Confirm,
}

/// New-game configuration screen state: the setup and the selected field.
#[derive(Debug, Clone)]
pub struct NewGameSetup {
    pub match_setup: MatchSetup,
    pub selected: SetupField,
}

impl NewGameSetup {
    pub fn new(default_difficulty: Difficulty, human_seat: usize, timers: Timers) -> Self {
        Self {
            match_setup: MatchSetup::new(default_difficulty, human_seat, timers),
            selected: SetupField::SeatType(0),
        }
    }

    pub fn fields() -> [SetupField; 13] {
        [
            SetupField::SeatType(0),
            SetupField::SeatType(1),
            SetupField::SeatType(2),
            SetupField::SeatType(3),
            SetupField::SeatDifficulty(0),
            SetupField::SeatDifficulty(1),
            SetupField::SeatDifficulty(2),
            SetupField::SeatDifficulty(3),
            SetupField::HumanSeat,
            SetupField::CpuStepDelay,
            SetupField::TurnTimer,
            SetupField::ResponseTimer,
            SetupField::Confirm,
        ]
    }

    pub fn select_next(&mut self) {
        let fields = Self::fields();
        let idx = fields.iter().position(|f| *f == self.selected).unwrap_or(0);
        self.selected = fields[(idx + 1) % fields.len()];
    }

    pub fn select_prev(&mut self) {
        let fields = Self::fields();
        let idx = fields.iter().position(|f| *f == self.selected).unwrap_or(0);
        self.selected = fields[(idx + fields.len() - 1) % fields.len()];
    }

    /// Space: changes the selected field (a seat's slot toggles).
    pub fn toggle_selected(&mut self) {
        let setup = &mut self.match_setup;
        match self.selected {
            SetupField::SeatType(seat) => setup.toggle_slot(seat),
            SetupField::SeatDifficulty(seat) => setup.cycle_difficulty(seat),
            SetupField::HumanSeat => setup.next_human_seat(),
            SetupField::CpuStepDelay => setup.timers.cycle_cpu(),
            SetupField::TurnTimer => setup.timers.cycle_turn(),
            SetupField::ResponseTimer => setup.timers.cycle_response(),
            SetupField::Confirm => {}
        }
    }

    /// Tab: the same as space.
    pub fn cycle_selected(&mut self) {
        self.toggle_selected();
    }
}
