//! Pure view model for the Main Menu and its dialogs, built without Bevy and tested on
//! its own (docs/ARCHITECTURE.md §4.1).

#[cfg(test)]
mod tests;

use rrmj_app::text::{difficulty_label, label_cpu, label_response, label_turn, seat_name};
use rrmj_core::agent::PlayerSlot;
use rrmj_i18n::t;

use super::{MenuAction, MenuPage, MenuState};
use crate::screens::clean_glyphs;
use crate::settings::Settings;

/// Plain strings and action bindings for the active Menu page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuVm {
    /// Active page.
    pub page: MenuPage,
    /// Wordmark subtitle.
    pub subtitle: String,
    /// Showcase card heading.
    pub showcase_heading: String,
    /// Showcase caption.
    pub showcase_caption: String,
    /// Hint inside the host portrait slot when no custom portrait is loaded.
    pub avatar_hint: String,
    /// Decorative SVG tile IDs displayed on the Main Menu showcase.
    pub showcase_tiles: Vec<&'static str>,
    /// Main menu entries (`(label, action)`).
    pub home_items: Vec<(String, MenuAction)>,
    /// New Game seat preview rows (read-only).
    pub setup_seats: Vec<(String, String)>,
    /// New Game editable rows (`(label, value, action)`).
    pub setup_fields: Vec<(String, String, MenuAction)>,
    /// Saved game rows (`(label, detail, action)`).
    pub save_rows: Vec<(String, String, MenuAction)>,
    /// Settings rows (`(label, value, action)`).
    pub setting_rows: Vec<(String, String, MenuAction)>,
    /// Dialog title for the open page.
    pub dialog_title: String,
    /// Start button label.
    pub start_label: String,
    /// Back button label.
    pub back_label: String,
    /// Empty-saves heading and guidance.
    pub empty_saves: String,
    /// Empty-saves guidance line.
    pub empty_saves_hint: String,
    /// Footer navigation hint.
    pub hints: String,
    /// Optional status/error line.
    pub notice: String,
}

/// Pure function from `menu` and `settings` to [`MenuVm`].
pub fn build(menu: &MenuState, settings: &Settings, active_pack_name: Option<&str>) -> MenuVm {
    let home_items = vec![
        (t!("menu-new-game").to_owned(), MenuAction::OpenNewGame),
        (t!("menu-saves").to_owned(), MenuAction::OpenSaves),
        (t!("menu-settings").to_owned(), MenuAction::OpenSettings),
        (t!("menu-exit").to_owned(), MenuAction::Quit),
    ];

    let setup_seats = (0..4)
        .map(|seat| {
            let role = match menu.setup.slots[seat] {
                PlayerSlot::Human | PlayerSlot::Remote => t!("new-game-human").to_owned(),
                PlayerSlot::Cpu => t!(
                    "new-game-cpu",
                    difficulty = difficulty_label(menu.setup.difficulties[seat])
                ),
            };
            (seat_name(seat).to_owned(), role)
        })
        .collect();

    let setup_fields = vec![
        (
            t!("field-seat").to_owned(),
            seat_name(menu.setup.human_seat).to_owned(),
            MenuAction::SetupSeat,
        ),
        (
            t!("field-cpu-delay").to_owned(),
            label_cpu(menu.setup.timers.cpu_step_delay_ms),
            MenuAction::SetupCpuDelay,
        ),
        (
            t!("field-turn-timer").to_owned(),
            label_turn(menu.setup.timers.turn_timer_ms),
            MenuAction::SetupTurnTimer,
        ),
        (
            t!("field-response-timer").to_owned(),
            label_response(menu.setup.timers.response_timer_ms),
            MenuAction::SetupResponseTimer,
        ),
    ];

    let save_rows = menu
        .saves
        .iter()
        .enumerate()
        .map(|(i, entry)| {
            (
                clean_glyphs(&entry.label),
                clean_glyphs(&entry.detail),
                MenuAction::LoadSave(i),
            )
        })
        .collect();

    let pack_value = active_pack_name
        .map(str::to_owned)
        .or_else(|| settings.pack.clone())
        .unwrap_or_else(|| t!("bevy-pack-default").to_owned());

    let setting_rows = vec![
        (
            t!("settings-difficulty").to_owned(),
            difficulty_label(settings.default_difficulty).to_owned(),
            MenuAction::SettingDifficulty,
        ),
        (
            t!("settings-seat").to_owned(),
            seat_name(settings.human_seat).to_owned(),
            MenuAction::SettingSeat,
        ),
        (
            t!("field-cpu-delay").to_owned(),
            label_cpu(settings.cpu_step_delay_ms),
            MenuAction::SettingCpuDelay,
        ),
        (
            t!("field-turn-timer").to_owned(),
            label_turn(settings.turn_timer_ms),
            MenuAction::SettingTurnTimer,
        ),
        (
            t!("field-response-timer").to_owned(),
            label_response(settings.response_timer_ms),
            MenuAction::SettingResponseTimer,
        ),
        (
            t!("bevy-pack-label").to_owned(),
            pack_value,
            MenuAction::SettingPack,
        ),
        (
            t!("bevy-reduced-motion").to_owned(),
            if settings.reduced_motion {
                t!("bevy-on").to_owned()
            } else {
                t!("bevy-off").to_owned()
            },
            MenuAction::SettingReducedMotion,
        ),
    ];

    let dialog_title = match menu.page {
        MenuPage::Home => t!("menu-title").to_owned(),
        MenuPage::NewGame => t!("new-game-title").to_owned(),
        MenuPage::Saves => t!("saves-title").to_owned(),
        MenuPage::Settings => t!("settings-title").to_owned(),
    };

    MenuVm {
        page: menu.page,
        subtitle: t!("bevy-subtitle").to_owned(),
        showcase_heading: t!("bevy-showcase-heading").to_owned(),
        showcase_caption: t!("bevy-showcase-caption").to_owned(),
        avatar_hint: t!("bevy-avatar-hint").to_owned(),
        showcase_tiles: vec!["1m", "2m", "3m", "5mr", "rd"],
        home_items,
        setup_seats,
        setup_fields,
        save_rows,
        setting_rows,
        dialog_title,
        start_label: t!("new-game-start").to_owned(),
        back_label: t!("bevy-back").to_owned(),
        empty_saves: t!("saves-none").to_owned(),
        empty_saves_hint: t!("bevy-no-saves-hint").to_owned(),
        hints: t!("bevy-menu-hints").to_owned(),
        notice: menu.notice.clone(),
    }
}
