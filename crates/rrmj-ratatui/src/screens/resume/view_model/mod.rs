//! The seat picker as plain values, read from its state; drawn by [`super::view`].

use rrmj_app::text::{SeatNames, label_cpu, label_response, label_turn};
use rrmj_i18n::t;
use rrmj_ratatui_ui::atoms::field::Field as FieldAtom;

use super::{Field, Kind, Resume};
use crate::ui::input::Keybinds;
use crate::widgets::form_dialog::{self, FormLine};
use crate::widgets::key_hints;

#[cfg(test)]
mod tests;

/// What the picker shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumeVm {
    /// The dialog: title, what is resumed, the seat it was saved in, fields, hints.
    pub dialog: form_dialog::Props,
}

/// The wording of each kind: title, what is resumed, saved seat's label, confirm, confirm
/// hint.
struct Wording {
    title: &'static str,
    what: String,
    saved: &'static str,
    confirm: &'static str,
    verb: &'static str,
}

fn wording(kind: Kind, name: &str) -> Wording {
    match kind {
        Kind::Save => Wording {
            title: t!("load-title"),
            what: t!("load-what", name = name),
            saved: t!("resume-played-as"),
            confirm: t!("load-confirm"),
            verb: t!("hint-load"),
        },
        Kind::Scenario => Wording {
            title: t!("scenario-title"),
            what: t!("scenario-what", name = name),
            saved: t!("resume-played-as"),
            confirm: t!("scenario-confirm"),
            verb: t!("hint-start"),
        },
        #[cfg(feature = "debug-menu")]
        Kind::Debug => Wording {
            title: t!("debug-scenario-title"),
            what: t!("scenario-what", name = name),
            saved: t!("resume-fixture-seat"),
            confirm: t!("debug-scenario-confirm"),
            verb: t!("hint-launch"),
        },
    }
}

/// The picker's view of `picker`, its hints naming `keys`' keys.
pub fn build(picker: &Resume, keys: &Keybinds) -> ResumeVm {
    let setup = picker.setup();
    let selected = picker.selected();
    let words = wording(picker.kind(), &setup.entry.label);
    let names = SeatNames::new(setup.recording.dealer, setup.selected_seat);
    let mut lines = vec![FormLine::Text(words.what)];
    #[cfg(feature = "debug-menu")]
    if picker.kind() == Kind::Debug {
        lines.push(FormLine::Hint(setup.entry.detail.clone()));
    }
    lines.push(FormLine::Blank);
    lines.push(FormLine::Fact {
        label: words.saved.into(),
        value: names.wind(setup.saved_human_seat).into(),
    });
    #[cfg(feature = "debug-menu")]
    let debug = picker.kind() == Kind::Debug;
    #[cfg(not(feature = "debug-menu"))]
    let debug = false;
    if !debug {
        lines.push(FormLine::Hint(t!("resume-advice").into()));
    }
    lines.push(FormLine::Blank);
    let seat = names.wind(setup.selected_seat);
    let seat = if setup.using_saved_seat() {
        t!("resume-same-seat", seat = seat)
    } else {
        t!("resume-other-seat", seat = seat)
    };
    let timers = &setup.timers;
    for field in picker.fields() {
        let (label, value) = match field {
            Field::HumanSeat => (t!("field-seat"), seat.clone()),
            Field::CpuStepDelay => (t!("field-cpu-delay"), label_cpu(timers.cpu_step_delay_ms)),
            Field::TurnTimer => (t!("field-turn-timer"), label_turn(timers.turn_timer_ms)),
            Field::ResponseTimer => (
                t!("field-response-timer"),
                label_response(timers.response_timer_ms),
            ),
            Field::Confirm => {
                lines.push(FormLine::Confirm {
                    label: words.confirm.into(),
                    selected: selected == Field::Confirm,
                });
                continue;
            }
        };
        lines.push(FormLine::Field(FieldAtom::new(
            label,
            value,
            selected == *field,
        )));
    }
    ResumeVm {
        dialog: form_dialog::Props {
            title: words.title.into(),
            lines,
            hints: key_hints::form(keys, words.verb),
            width_pct: 80,
            height_pct: 76,
        },
    }
}
