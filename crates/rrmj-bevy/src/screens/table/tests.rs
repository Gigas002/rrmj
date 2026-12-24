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
    let names = SeatNames::new(0, 0);
    apply_event_reactions(&events, names, &mut table, &mut live2d);

    assert_eq!(table.callouts[1].as_ref().unwrap().tone, SpeechTone::Call);
    assert_eq!(table.callouts[2].as_ref().unwrap().tone, SpeechTone::Call);
    assert_eq!(table.callouts[3].as_ref().unwrap().tone, SpeechTone::Call);
    assert_eq!(table.callouts[0].as_ref().unwrap().tone, SpeechTone::Riichi);
    assert_eq!(table.active_cutin.as_ref().unwrap().kind, CutinKind::Riichi);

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
    apply_event_reactions(&win, names, &mut table, &mut live2d);
    assert_eq!(table.callouts[0].as_ref().unwrap().tone, SpeechTone::Win);
    assert_eq!(table.active_cutin.as_ref().unwrap().kind, CutinKind::Tsumo);

    // Deferred HandResult promotes once the winning cut-in completes.
    table.pending_overlay = Some(TableOverlay::Pause);
    assert!(!tick_cutin(&mut table, 0.5));
    assert_eq!(table.overlay, TableOverlay::None);
    assert!(tick_cutin(&mut table, 2.0));
    assert!(table.active_cutin.is_none());
    assert_eq!(table.overlay, TableOverlay::Pause);

    assert!(!tick_callouts(&mut table.callouts, 1.0));
    assert!(tick_callouts(&mut table.callouts, 3.0));
    assert!(table.callouts.iter().all(Option::is_none));
}

#[test]
fn ron_followed_by_hand_started_in_same_batch_keeps_cutin_active() {
    let mut table = TableState::default();
    let mut live2d = Live2dStage::default();
    let names = SeatNames::new(0, 1);
    let batch = vec![
        Event::Won {
            seat: 1,
            scoring: ScoringResult {
                winner: 1,
                win_type: WinType::Ron { from: 0 },
                yaku: Vec::new(),
                dora: 0,
                ura_dora: 0,
                aka_dora: 0,
                han: 2,
                fu: 30,
                payments: Vec::new(),
                deltas: [-2000, 2000, 0, 0],
                open: false,
                kiriage: false,
            },
        },
        Event::HandStarted {
            dealer: 1,
            round_wind: rrmj_core::game::RoundWind::East,
            kyoku: 2,
            honba: 0,
        },
    ];
    apply_event_reactions(&batch, names, &mut table, &mut live2d);
    assert_eq!(table.active_cutin.as_ref().unwrap().kind, CutinKind::Ron);
    assert!(table.callouts[1].is_some());
}
