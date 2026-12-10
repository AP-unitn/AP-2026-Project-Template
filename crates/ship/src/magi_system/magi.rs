use crate::magi_system::results_personalities::*;
use geometry::Cell;
use shared::{IslandId, ShipId};

pub trait Magi {
    fn traits(&self) -> &PersonalityTraits;

    fn actions_map(&self) -> &ActionPersonalityMap;

    fn evaluate_action_type(&mut self) -> &EvaluatedResults;

    fn evaluate_cell_to_move(&mut self) -> Cell;

    fn evaluate_island_to_moor(&mut self) -> IslandId;

    fn evaluate_ship_to_bombard(&mut self) -> ShipId;

    // fn evaluate_propose_alliance_to(&mut self) -> ShipId;

    // fn evaluate_accept_alliace_to(&mut self) -> ShipId;

    fn make_decision(&mut self) -> ();
}
