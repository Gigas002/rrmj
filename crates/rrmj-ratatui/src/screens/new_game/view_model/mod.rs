//! The new-game form as plain values, read from its state; drawn by [`super::view`].

use rrmj_app::text::{difficulty_label, label_cpu, label_response, label_turn, seat_name};
use rrmj_core::agent::PlayerSlot;
use rrmj_ratatui_ui::atoms::field::Field as FieldAtom;

use super::{Field, NewGame};
use crate::ui::input::Keybinds;
use crate::widgets::form_dialog::{self, FormLine};
use crate::widgets::key_hints;

#[cfg(test)]
mod tests;

/// What the form shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewGameVm {
    /// The dialog: title, seats, settings, confirm, hints.
    pub dialog: form_dialog::Props,
}

/// The form's view of `form`, its hints naming `keys`' keys.
pub fn build(form: &NewGame, keys: &Keybinds) -> NewGameVm {
    let setup = form.setup();
    let selected = form.selected();
    let mut lines: Vec<FormLine> = (0..4)
        .map(|seat| {
            let player = match setup.slots[seat] {
                PlayerSlot::Human => "Human".into(),
                PlayerSlot::Cpu | PlayerSlot::Remote => {
                    format!("CPU ({})", difficulty_label(setup.difficulties[seat]))
                }
            };
            let selected = selected == Field::SeatDifficulty(seat);
            FormLine::Field(FieldAtom::new(seat_name(seat), player, selected))
        })
        .collect();
    lines.push(FormLine::Blank);
    let timers = &setup.timers;
    let fields = [
        (
            "Your seat",
            seat_name(setup.human_seat).to_string(),
            Field::HumanSeat,
        ),
        (
            "CPU decision delay",
            label_cpu(timers.cpu_step_delay_ms),
            Field::CpuStepDelay,
        ),
        (
            "Turn timer",
            label_turn(timers.turn_timer_ms),
            Field::TurnTimer,
        ),
        (
            "Call response timer",
            label_response(timers.response_timer_ms),
            Field::ResponseTimer,
        ),
    ];
    lines.extend(fields.into_iter().map(|(label, value, field)| {
        FormLine::Field(FieldAtom::new(label, value, selected == field))
    }));
    lines.push(FormLine::Confirm {
        label: "Start match".into(),
        selected: selected == Field::Confirm,
    });
    NewGameVm {
        dialog: form_dialog::Props {
            title: "New game setup".into(),
            lines,
            hints: key_hints::form(keys, "start"),
            width_pct: 80,
            height_pct: 78,
        },
    }
}
