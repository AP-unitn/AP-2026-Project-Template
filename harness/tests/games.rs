//! Whole games through the harness, with stub Ships.

mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use admiralty::protocol::{Outcome, StartError};
use common::conformance::GenError;
use common::shared::{ShipId, TurnMode};
use harness::GameChart;
use harness::run_game;

use support::{config, holders, watched};

#[test]
fn holders_reach_the_round_cap_in_both_modes() {
    for mode in [TurnMode::Simultaneous, TurnMode::Sequential] {
        let report = run_game::<GameChart>(&config(5, 200, mode), holders()).expect("generates");
        assert_eq!(report.rounds, 5);
        let Some(Outcome::RoundCap { ranking }) = report.outcome else {
            panic!("expected the round cap, got {:?}", report.outcome);
        };
        assert!(ranking.iter().all(|s| s.sunk_round.is_none() && s.full_clues == 0));
        assert_eq!(report.record.rounds.len(), 5);
        assert!(report.record.rounds.iter().all(|r| r.mode == mode));
    }
}

#[test]
fn the_same_seed_plays_the_same_game() {
    let a = run_game::<GameChart>(&config(8, 200, TurnMode::Simultaneous), holders()).expect("generates");
    let b = run_game::<GameChart>(&config(8, 200, TurnMode::Simultaneous), holders()).expect("generates");
    assert_eq!(a.record, b.record);
    assert_eq!(a.history, b.history);
    assert_eq!(a.outcome, b.outcome);
}

#[test]
fn a_failed_generation_starts_no_ship() {
    let started = Arc::new(AtomicBool::new(false));
    let mut bad = config(5, 100, TurnMode::Simultaneous);
    bad.params.archipelago_radius = bad.params.vision_range;
    let ships = ShipId::ALL.iter().map(|_| watched(&started)).collect();
    let result = run_game::<GameChart>(&bad, ships);
    assert_eq!(result.err(), Some(StartError::Generation(GenError::VisionRangeTooHigh)));
    assert!(!started.load(Ordering::SeqCst));
}
