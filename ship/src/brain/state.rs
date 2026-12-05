use geometry::Cell;
use shared::{IslandId, ShipId};

/// High-level strategic objective.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum State {
    Explore { island: Option<IslandId> },

    GatherClue { island: IslandId },

    Chase { target: ShipId },

    Attack { target: ShipId },

    Repair { island: IslandId },

    ReachTreasure { destination: Cell },

    Flee,
}

impl Default for State {
    fn default() -> Self {
        Self::Explore { island: None }
    }
}
