//! Game harness: builds the Chart, spawns the 6 Ship threads via `admiralty::play`,
//! and prints the final summary.

use std::io::Write;

pub mod cli;
pub mod fleet;

use admiralty::CartographerMain;
use admiralty::ShipMain;
use admiralty::protocol::{Chart, Outcome, Report, StartError, WelcomeMap};
use admiralty::record::GameRecord;
use common::shared::Round;

use crate::cli::{Command, Config, USAGE};

/// Exit codes of the `rustdoit-harness` binary.
pub mod exit {
    /// The game was played (or the help was printed).
    pub const OK: u8 = 0;
    /// The world could not be generated, so no game started.
    pub const START_FAILED: u8 = 1;
    /// The command line was invalid; nothing was played.
    pub const BAD_COMMAND_LINE: u8 = 2;
}

/// The Chart the harness plays on: our Chart, with the group's Islands.
pub type GameChart = rustdoit_chart::Chart<rustdoit_chart::GroupRoster>;

/// Everything one finished game leaves behind.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct GameReport {
    /// The last round played (0 if none was).
    pub rounds: Round,
    /// The outcome the Chart reports, `None` if the game did not end.
    pub outcome: Option<Outcome>,
    /// The record of the game, seed included.
    pub record: GameRecord,
    /// The reports sent to the Ships, round by round.
    pub history: Vec<Vec<Report>>,
}

/// Runs one game without a Cartographer.
///
/// # Errors
/// Fails if the world cannot be generated; then no Ship is started.
pub fn run_game<C: Chart>(config: &Config, ships: Vec<ShipMain<WelcomeMap>>) -> Result<GameReport, StartError> {
    run_game_with::<C>(config, ships, None)
}

/// Same as [`run_game`], but with an optional Cartographer thread.
///
/// Returns once the game is over. A Ship that panics or never answers holds
/// every round; the game still ends.
///
/// # Errors
/// Same as [`run_game`].
pub fn run_game_with<C: Chart>(
    config: &Config,
    ships: Vec<ShipMain<WelcomeMap>>,
    cartographer: Option<CartographerMain>,
) -> Result<GameReport, StartError> {
    // drop immediately if unused, otherwise admiralty::play holds the channel open and logs drops
    let cartographer = cartographer.unwrap_or_else(|| Box::new(drop));
    let engine = admiralty::play::<C>(config.seed, &config.params, config.mode, ships, Some(cartographer))?;
    let record = engine.record().clone();
    let history = engine.history().to_vec();
    let rounds: Round = record.rounds.last().map_or(0, |r| r.round);
    Ok(GameReport {
        rounds,
        outcome: engine.chart().outcome(),
        record,
        history,
    })
}

/// The whole binary, testable: parses `args`, plays one game with the Ships
/// from `ships` (called only for a valid command line), writes the outcome to
/// `out` and every error to `err`. Returns the process exit code from [`exit`].
pub fn execute<C, I, S, O, E>(
    args: I,
    ships: impl FnOnce() -> Vec<ShipMain<WelcomeMap>>,
    out: &mut O,
    err: &mut E,
) -> u8
where
    C: Chart,
    I: IntoIterator<Item = S>,
    S: Into<String>,
    O: Write,
    E: Write,
{
    let config = match cli::parse(args) {
        Ok(Command::Run(config)) => config,
        Ok(Command::Help) => {
            let _ = writeln!(out, "{USAGE}");
            return exit::OK;
        }
        Err(e) => {
            let _ = writeln!(err, "error: {e}\n\n{USAGE}");
            return exit::BAD_COMMAND_LINE;
        }
    };
    match run_game::<C>(&config, ships()) {
        Ok(report) => {
            let _ = writeln!(out, "{:?}", report.outcome);
            exit::OK
        }
        Err(e) => {
            let _ = writeln!(err, "error: {e}");
            exit::START_FAILED
        }
    }
}
