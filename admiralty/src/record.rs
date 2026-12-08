//! The game record and its replay (Protocol §14, WG #101).
//!
//! The record holds the game seed, so it is returned as a value and never logged:
//! Ships share the process and could read the logs to find the Treasure.

use common::shared::{Params, Round, Seed, ShipId};

use crate::protocol::{Action, Chart, Letter, Report, TurnMode};

///An action as applied (a late Ship is recorded as `Hold`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Applied {
    /// Who.
    pub ship: ShipId,
    /// What was applied.
    pub action: Action,
}

/// One round, in application order.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RoundRecord {
    /// Round.
    pub round: Round,
    /// Mode it was played in.
    pub mode: TurnMode,
    /// Applied actions, in order.
    pub applied: Vec<Applied>,
    /// Accepted letters with their real sender.
    pub letters: Vec<(ShipId, Letter)>,
}

/// Enough to replay a game exactly.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct GameRecord {
    /// Game seed, secret while the game runs.
    pub seed: Seed,
    /// Parameters.
    pub params: Params,
    /// One entry per round.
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

/// Reports of a game, one list per round.
pub type Reports<C> = Vec<Vec<Report<<C as Chart>::Event>>>;

/*Regenerates the Chart from the seed and reapplies every action in order, then
`advance_round` unless the game ended. A refused action is skipped instead of
panicking, so a divergence shows up as different reports.
Replays `record` on a fresh Chart and returns the reports of every round.*/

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
