//! Support for the harness tests: short configurations and stub Ships.

#![allow(dead_code)]

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use admiralty::ShipMain;
use admiralty::protocol::WelcomeMap;
use common::shared::{ShipId, TurnMode};
use harness::cli::Config;
use harness::fleet::hold;

/// A short game, replayed afterwards: at most `rounds` rounds, each of at most `deadline_ms`.
pub fn config(rounds: u32, deadline_ms: u32, mode: TurnMode) -> Config {
    let mut c = Config {
        mode,
        verify_replay: true,
        ..Config::default()
    };
    c.params.round_cap = rounds;
    c.params.round_deadline_ms = deadline_ms;
    c
}

/// Six Ships that hold at once: fast and deterministic.
pub fn holders() -> Vec<ShipMain<WelcomeMap>> {
    ShipId::ALL.iter().map(|_| hold()).collect()
}

/// A Ship that only records whether it was ever started.
pub fn watched(started: &Arc<AtomicBool>) -> ShipMain<WelcomeMap> {
    let started = Arc::clone(started);
    Box::new(move |_| started.store(true, Ordering::SeqCst))
}
