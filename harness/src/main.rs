//! Entry point for `rustdoit-harness`: one game with La Ciurma in the six slots.

#![deny(unsafe_code)]
#![deny(clippy::pedantic)]

use std::process::ExitCode;

use admiralty::play;
use admiralty::protocol::Chart as _;
use harness::GameChart;
use harness::cli::{Command, USAGE, parse};
use harness::fleet::fleet;

fn main() -> ExitCode {
    let config = match parse(std::env::args().skip(1)) {
        Ok(Command::Run(config)) => config,
        Ok(Command::Help) => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Err(e) => {
            eprintln!("error: {e}\n\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    // `Some(Box::new(drop))` rather than `None`: without a Cartographer the engine would warn every round
    match play::<GameChart>(
        config.seed,
        &config.params,
        config.mode,
        fleet(),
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
