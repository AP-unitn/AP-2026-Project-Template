//! Game harness: builds the Chart, spawns the 6 Ship threads via `admiralty::play`,
//! and prints the final summary.

pub mod fleet;

/// The Chart the harness plays on.
///
/// Uses the basic roster for now: the group's Islands are not on `main` yet.
pub type GameChart = rustdoit_chart::Chart<rustdoit_chart::BasicRoster>;
