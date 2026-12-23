use rrmj_app::{Match, MatchSetup, Timers};
use rrmj_core::ai::Difficulty;
use rrmj_core::rules::{RulesConfig, RulesProfileId};

use super::*;
use crate::config::Locations;

#[test]
fn discarding_a_tile_advances_match_and_save_writes_shared_recording() {
    let dir = tempfile::tempdir().unwrap();
    let locs = Locations::in_dirs(dir.path(), dir.path());
    let settings = Settings {
        locations: locs,
        ..Settings::default()
    };
    let setup = MatchSetup::new(Difficulty::Medium, 0, Timers::default());
    let mut session = Match::new(
        &setup,
        RulesConfig::default_for(RulesProfileId::Standard),
        42,
    )
    .unwrap();
    let _ = session.run_decision(std::time::Duration::ZERO).unwrap();

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
        .init_state::<AppScreen>()
        .add_message::<AppExit>()
        .insert_resource(settings)
        .insert_resource(ActiveMatch {
            session: Some(session),
            initial_message: String::new(),
        })
        .init_resource::<TableState>()
        .add_systems(
            Update,
            |settings: Res<Settings>,
             mut active: ResMut<ActiveMatch>,
             mut table: ResMut<TableState>,
             mut next: ResMut<NextState<AppScreen>>,
             mut exit: MessageWriter<AppExit>| {
                let s = active.session.as_mut().unwrap();
                let before = s.game().events().len();
                apply_table_action(
                    TableAction::Tile(0),
                    s,
                    &settings,
                    &mut table,
                    &mut next,
                    &mut exit,
                );
                assert!(s.game().events().len() > before);
                apply_table_action(
                    TableAction::SaveNow,
                    s,
                    &settings,
                    &mut table,
                    &mut next,
                    &mut exit,
                );
            },
        );

    app.update();
    let saved = Library::new(app.world().resource::<Settings>().resolved_recordings_dir())
        .list(rrmj_core::replay::GameStatus::InProgress)
        .unwrap();
    assert_eq!(saved.len(), 1);
}
