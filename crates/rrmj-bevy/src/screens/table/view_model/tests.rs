use rrmj_app::{Match, MatchSetup, Timers};
use rrmj_core::ai::Difficulty;
use rrmj_core::rules::{RulesConfig, RulesProfileId};

use super::*;

fn sample_match() -> Match {
    let setup = MatchSetup::new(Difficulty::Medium, 0, Timers::default());
    Match::new(
        &setup,
        RulesConfig::default_for(RulesProfileId::Standard),
        42,
    )
    .unwrap()
}

#[test]
fn table_vm_builds_four_seats_and_initial_hand() {
    let mut session = sample_match();
    // Run forced initial draw for East (human dealer).
    let _ = session.run_decision(std::time::Duration::ZERO).unwrap();
    let state = TableState::default();
    let vm = build(&session, &state);
    assert_eq!(vm.seats[0].wind_key, "east");
    assert!(vm.seats[0].dealer);
    assert!(vm.seats[0].is_human);
    assert_eq!(vm.seats[0].score, "25,000");
    assert_eq!(vm.own_hand.len(), 14);
    assert!(vm.own_hand.iter().all(|t| t.action.is_some()));
    assert_eq!(vm.center.dora_indicators.len(), 1);
    assert!(
        vm.actions
            .iter()
            .any(|a| a.action == TableAction::DiscardSelected)
    );
}

#[test]
fn format_score_handles_zero_and_negatives() {
    assert_eq!(format_score(25000), "25,000");
    assert_eq!(format_score(0), "0");
    assert_eq!(format_score(-1200), "-1,200");
}
