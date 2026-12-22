//! Entry point for `rustdoit-harness`: one game with six `HoldShip` for now.

#![deny(unsafe_code)]
#![deny(clippy::pedantic)]

use std::process::ExitCode;

use admiralty::play;
use admiralty::protocol::Chart as _;
use common::shared::{Params, Seed, ShipId, TurnMode};
use harness::GameChart;
use harness::fleet::hold;

// fixed, so that every run plays the same game
const SEED: Seed = 1;

fn main() -> ExitCode {
    let ships = ShipId::ALL.into_iter().map(|_| hold()).collect();
    // `Some(Box::new(drop))` rather than `None`: without a Cartographer the engine would warn every round
    match play::<GameChart>(
        SEED,
        &Params::default(),
        TurnMode::Simultaneous,
        ships,
        Some(Box::new(drop)),
    ) {
        Ok(engine) => {
            println!("{:?}", engine.chart().outcome());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
