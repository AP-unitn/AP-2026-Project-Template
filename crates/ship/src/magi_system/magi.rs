use crate::magi_system::results_personalities::*;

pub trait Magi {
    fn traits(&self) -> &PersonalityTraits;

    fn actions_map(&self) -> &ActionPersonalityMap;

    fn evaluate(&mut self) -> &EvaluatedResults;

    fn make_decision(&mut self) -> ();
}
