use crate::brain::{Action, Brain, Goal};
use crate::diplomacy::Diplomacy;
use crate::world::WorldModel;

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
    }
}
