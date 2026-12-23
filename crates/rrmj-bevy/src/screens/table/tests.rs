use rrmj_app::{Match, MatchSetup, Timers};
use rrmj_bevy_infra::live2d::Live2dStage;
use rrmj_bevy_ui::atoms::speech_bubble::SpeechTone;
use rrmj_core::ai::Difficulty;
use rrmj_core::event::Event;
use rrmj_core::hand::{KanForm, MeldKind};
use rrmj_core::rules::{RulesConfig, RulesProfileId};
use rrmj_core::scoring::{ScoringResult, WinType};
use rrmj_core::tile::Tile;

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
        .init_resource::<Live2dStage>()
        .add_systems(
            Update,
            |settings: Res<Settings>,
             mut active: ResMut<ActiveMatch>,
             mut table: ResMut<TableState>,
             mut live2d: ResMut<Live2dStage>,
             mut next: ResMut<NextState<AppScreen>>,
             mut exit: MessageWriter<AppExit>| {
                let s = active.session.as_mut().unwrap();
                let before = s.game().events().len();
                apply_table_action(
                    TableAction::Tile(0),
                    s,
                    &settings,
                    &mut table,
                    &mut live2d,
                    &mut next,
                    &mut exit,
                );
                assert!(s.game().events().len() > before);
                apply_table_action(
                    TableAction::SaveNow,
                    s,
                    &settings,
                    &mut table,
                    &mut live2d,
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

#[test]
fn call_riichi_and_win_events_trigger_speech_callouts_and_expire() {
    let tile = Tile::man(1);
    let mut table = TableState::default();
    let mut live2d = Live2dStage::default();

    let events = vec![
        Event::Called {
            seat: 1,
            from: 0,
            meld: MeldKind::Pon,
            tiles: vec![tile, tile, tile],
        },
        Event::Called {
            seat: 2,
            from: 1,
            meld: MeldKind::Chi,
            tiles: vec![tile, Tile::man(2), Tile::man(3)],
        },
        Event::Called {
            seat: 3,
            from: 2,
            meld: MeldKind::Kan(KanForm::Open),
            tiles: vec![tile, tile, tile, tile],
        },
        Event::RiichiDeclared {
            seat: 0,
            discard: tile,
        },
    ];
    apply_event_reactions(&events, &mut table, &mut live2d);

    assert_eq!(table.callouts[1].as_ref().unwrap().tone, SpeechTone::Call);
    assert_eq!(table.callouts[2].as_ref().unwrap().tone, SpeechTone::Call);
    assert_eq!(table.callouts[3].as_ref().unwrap().tone, SpeechTone::Call);
    assert_eq!(table.callouts[0].as_ref().unwrap().tone, SpeechTone::Riichi);

    let win = vec![Event::Won {
        seat: 0,
        scoring: ScoringResult {
            winner: 0,
            win_type: WinType::Tsumo,
            yaku: Vec::new(),
            dora: 0,
            ura_dora: 0,
            aka_dora: 0,
            han: 1,
            fu: 30,
            payments: Vec::new(),
            deltas: [0; 4],
            open: false,
            kiriage: false,
        },
    }];
    apply_event_reactions(&win, &mut table, &mut live2d);
    assert_eq!(table.callouts[0].as_ref().unwrap().tone, SpeechTone::Win);

    assert!(!tick_callouts(&mut table.callouts, 1.0));
    assert!(tick_callouts(&mut table.callouts, 3.0));
    assert!(table.callouts.iter().all(Option::is_none));
}
