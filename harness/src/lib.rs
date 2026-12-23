//! Game harness: builds the Chart, spawns the 6 Ship threads via `admiralty::play`,
//! and prints the final summary.

pub mod cli;
pub mod fleet;

use admiralty::CartographerMain;
use admiralty::protocol::{Chart, Outcome, Report, StartError, WelcomeMap};
use admiralty::record::GameRecord;
use admiralty::ShipMain;
use common::shared::Round;

use crate::cli::Config;

/// The Chart the harness plays on.
///
/// Uses the basic roster for now: the group's Islands are not on `main` yet.
pub type GameChart = rustdoit_chart::Chart<rustdoit_chart::BasicRoster>;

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
