use std::time::Instant;

use geometry::Cell;

use crate::diplomacy::DiplomaticReport;
use crate::world::{GameSnapshot, Observation, StaticWorld};

/// Information available during the decision cycle.
pub(crate) struct DecisionContext<'a> {
    pub(crate) world: &'a StaticWorld,
    pub(crate) snapshot: &'a GameSnapshot,
    pub(crate) report: &'a DiplomaticReport,

    pub(crate) observations: &'a [Observation],

    // Temporary, until ShipMemory is integrated.
    pub(crate) trusted_treasure: Option<Cell>,

    // Safe computational cutoff for this round.
    pub(crate) deadline: Instant,
    // TODO: ShipMemory.
}

impl DecisionContext<'_> {
    pub(crate) fn has_time(&self) -> bool {
        Instant::now() < self.deadline
    }
}
