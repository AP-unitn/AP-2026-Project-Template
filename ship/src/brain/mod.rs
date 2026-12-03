mod priorities;

use crate::brain::State::Flee;
use crate::brain::priorities::{can_declare, is_in_critical_danger};
use crate::diplomacy::DiplomaticReport;
use crate::world::{StaticWorld, WorldModel};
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

// TODO: import Action from the shared protocol.

/// High-level strategic objective.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum State {
    #[default]
    Explore,
    GatherClue,
    Chase,
    Attack,
    Repair,
    ReachTreasure,
    Flee,
}

/// Strategic decision-making component.
#[derive(Debug)]
pub(crate) struct Brain<'a> {
    state: State,
    static_world: &'a StaticWorld,
    // TODO: utility weights.
    // TODO: strategic memory.
}

impl Brain<'_> {
    /// Selects one action for the current round.
    pub(crate) fn decide(&mut self, world: &WorldModel, report: &DiplomaticReport) -> Action {
        if let Some(action) = self.update_state(world, report) {
            return action;
        }
        self.select_action(world, report)
    }

    /// Evaluates the context and updates the strategic state.
    fn update_state(&mut self, _world: &WorldModel, _report: &DiplomaticReport) -> Option<Action> {
        //P0
        let position = _world.snapshot().unwrap().me().position();

        // TODO: evaluate priorities and utilities.

        //TODO when integrating memory should use clue management to retrive possible treasure.
        let treasure = None;

        if can_declare(treasure, position) {
            return Some(Action::Declare);
        }

        if is_in_critical_danger(self.static_world, _world.snapshot()?) {
            self.state = Flee;
            return None;
        }

        None
    }

    /// Selects an action according to the current state.
    fn select_action(&self, _world: &WorldModel, _report: &DiplomaticReport) -> Action {
        match self.state {
            State::Explore => Action::Hold,
            State::GatherClue => Action::Hold,
            State::Chase => Action::Hold,
            State::Attack => Action::Hold,
            State::Repair => Action::Hold,
            State::ReachTreasure => Action::Hold,
            State::Flee => Action::Hold,
        }
    }
}
