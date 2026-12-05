use crate::brain::Brain;
use crate::diplomacy::Diplomacy;
use crate::world::WorldModel;
use geometry::Cell;
use shared::{IslandId, ShipId};

#[non_exhaustive]
#[derive(Copy, Clone, PartialEq, Eq, Debug)] // proposed
pub enum Action {
    Move { to: Cell },                   // defined in Main 5.4
    Moor { island: IslandId },           // proposed
    AskClue,                             // defined in Main 5.3: the Island you are moored at
    Bombard { target: ShipId },          // defined in Main 5.5
    ProposeAlliance { to: ShipId },      // defined in Main 5.3, 5.7
    AcceptAlliance { proposer: ShipId }, // defined in Main 5.3, 5.7
    BreakAlliance,                       // defined in Main 5.7: at most one ally
    Declare,                             // defined in Main 5.3: your current cell
    Hold,                                // defined in Main 5.3
}

/// Coordinates the Ship subsystems.
#[derive(Debug, Default)]
pub struct ShipAgent {
    world: WorldModel,
    brain: Brain,
}

impl ShipAgent {
    /// Creates a new Ship.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Runs the preliminary high-level decision cycle.
    ///
    /// This is not yet the Admiralty protocol interface.
    pub fn plan_round(&mut self, round: u32) -> Action {
        // 1. Update knowledge
        self.world.update_round(round);

        // 2. Evaluate diplomatic situation
        let diplomatic_report = Diplomacy::assess(&self.world);

        // 3. Select strategic objective
        //self.brain.choose_goal(&self.world, &diplomatic_report)

        Action::Hold
    }
}
