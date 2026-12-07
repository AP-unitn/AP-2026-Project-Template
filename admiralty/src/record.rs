//! The record of a game and its replay (Protocol §14, WG #101).
//!
//! The record is a typed value returned at the end of the game, **never
//! logged**: it holds the game seed, and the Ships run in the same process
//! and could read the logs, regenerate the world and find the Treasure.
use common::shared::{Params, Round, Seed, ShipId};

use crate::protocol::{Action, Chart, Letter, Report, TurnMode};

/// One action as it was applied (after defaults and refusals: a late Ship is `Hold`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Applied {
    /// Who.
    pub ship: ShipId,
    /// What was applied.
    pub action: Action,
}

/// What happened in one round, in application order.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RoundRecord {
    /// The round.
    pub round: Round,
    /// The mode it was played in.
    pub mode: TurnMode,
    /// Every applied action, in the order applied.
    pub applied: Vec<Applied>,
    /// Every accepted letter, with its real sender.
    pub letters: Vec<(ShipId, Letter)>,
}

/// Seed, parameters and every accepted action: enough to replay the game exactly.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct GameRecord {
    /// The game seed. Secret while the game runs.
    pub seed: Seed,
    /// The parameters.
    pub params: Params,
    /// One entry per round played.
    pub rounds: Vec<RoundRecord>,
}

impl GameRecord {
    /// An empty record.
    #[must_use]
    pub fn new(seed: Seed, params: Params) -> Self {
        Self {
            seed,
            params,
            rounds: Vec::new(),
        }
    }
}

/// The reports of a game, one list per round.
pub type Reports<C> = Vec<Vec<Report<<C as Chart>::Event>>>;

/// Replays `record` on a fresh Chart, without threads, and returns the reports
/// of every round (actions first, then `advance_round`), to compare with the
/// original game's history kept by the engine.
///
/// An action the replayed Chart refuses is skipped, so a divergence shows up
/// as different reports instead of a panic.
///
/// # Errors
/// The Chart's generation error.
pub fn replay<C: Chart>(record: &GameRecord) -> Result<Reports<C>, C::GenError> {
    let mut chart = C::generate(record.seed, &record.params)?;
    let mut out = Vec::new();
    for round in &record.rounds {
        let mut reports = Vec::new();
        let mut over = false;
        for a in &round.applied {
            if let Ok(v) = chart.validate(a.ship, &a.action) {
                reports.extend(chart.apply(v));
            }
            over = chart.outcome().is_some();
        }
        if !over {
            reports.extend(chart.advance_round());
        }
        out.push(reports);
    }
    Ok(out)
}
