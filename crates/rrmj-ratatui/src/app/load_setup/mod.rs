use rrmj_app::{RecordingEntry, ResumeSetup, ScenarioEntry, Timers};
use rrmj_core::replay::GameRecording;

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResumeSetupKind {
    SavedGame,
    Scenario,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadSetupField {
    HumanSeat,
    CpuStepDelay,
    TurnTimer,
    ResponseTimer,
    Confirm,
}

/// Seat picker shown after choosing a save or a scenario: the setup and the selected field.
#[derive(Debug, Clone)]
pub struct LoadGameSetup {
    pub resume: ResumeSetup,
    pub selected: LoadSetupField,
}

impl LoadGameSetup {
    pub fn new(
        entry: RecordingEntry,
        recording: GameRecording,
        fallback_human_seat: usize,
        fallback: Timers,
    ) -> Self {
        Self::from(ResumeSetup::new(
            entry,
            recording,
            fallback_human_seat,
            fallback,
        ))
    }

    pub fn from_scenario(
        entry: ScenarioEntry,
        recording: GameRecording,
        fallback_human_seat: usize,
        fallback: Timers,
    ) -> Self {
        Self::from(ResumeSetup::from_scenario(
            entry,
            recording,
            fallback_human_seat,
            fallback,
        ))
    }

    fn from(resume: ResumeSetup) -> Self {
        Self {
            resume,
            selected: LoadSetupField::HumanSeat,
        }
    }

    pub fn select_next(&mut self) {
        self.selected = match self.selected {
            LoadSetupField::HumanSeat => LoadSetupField::CpuStepDelay,
            LoadSetupField::CpuStepDelay => LoadSetupField::TurnTimer,
            LoadSetupField::TurnTimer => LoadSetupField::ResponseTimer,
            LoadSetupField::ResponseTimer => LoadSetupField::Confirm,
            LoadSetupField::Confirm => LoadSetupField::HumanSeat,
        };
    }

    pub fn select_prev(&mut self) {
        self.selected = match self.selected {
            LoadSetupField::HumanSeat => LoadSetupField::Confirm,
            LoadSetupField::CpuStepDelay => LoadSetupField::HumanSeat,
            LoadSetupField::TurnTimer => LoadSetupField::CpuStepDelay,
            LoadSetupField::ResponseTimer => LoadSetupField::TurnTimer,
            LoadSetupField::Confirm => LoadSetupField::ResponseTimer,
        };
    }

    /// Changes the selected field: the next seat or preset; nothing on Confirm.
    pub fn cycle_selected(&mut self) {
        let resume = &mut self.resume;
        match self.selected {
            LoadSetupField::HumanSeat => resume.cycle_seat(),
            LoadSetupField::CpuStepDelay => resume.timers.cycle_cpu(),
            LoadSetupField::TurnTimer => resume.timers.cycle_turn(),
            LoadSetupField::ResponseTimer => resume.timers.cycle_response(),
            LoadSetupField::Confirm => {}
        }
    }
}
