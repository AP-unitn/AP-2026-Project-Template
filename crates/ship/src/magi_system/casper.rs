use crate::magi_system::magi::Magi;
use crate::magi_system::results_personalities::*;
use geometry::Cell;
use shared::{IslandId, ShipId};

pub struct Casper {
    traits: PersonalityTraits,
    action_map: ActionPersonalityMap,
    choosen_results: ChoosenResults,
    evaluated_results: EvaluatedResults,
}

impl Casper {
    pub fn new() -> Self {
        Self {
            traits: PersonalityTraits {
                traits: vec![
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Aggression,
                        value: 0.10,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Defensiveness,
                        value: 1.00,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::RiskTolerance,
                        value: 0.10,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::ClueSeeking,
                        value: 0.95,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Exploration,
                        value: 0.90,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::TerritorialControl,
                        value: 0.40,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Cooperation,
                        value: 0.85,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Opportunism,
                        value: 0.30,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Caution,
                        value: 0.95,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Adaptability,
                        value: 0.70,
                    },
                ],
            },
            choosen_results: ChoosenResults::new(),
            action_map: ActionPersonalityMap::new(),
            evaluated_results: EvaluatedResults::new(),
        }
    }
}

impl Magi for Casper {
    fn traits(&self) -> &PersonalityTraits {
        &self.traits
    }

    fn actions_map(&self) -> &ActionPersonalityMap {
        &self.action_map
    }

    fn make_decision(&mut self) -> () {}

    fn evaluate_action_type(&mut self) -> &EvaluatedResults {
        for (action, traits) in &self.action_map.map {
            let mut sum: f64 = 0.0;
            for trait_ in traits.traits.iter() {
                sum = sum + (self.choosen_results.get(*action).unwrap() * self.traits.get(trait_.trait_type).unwrap());
            }
            self.evaluated_results.set(*action, sum);
        }

        &self.evaluated_results
    }

    fn evaluate_cell_to_move(&mut self) -> geometry::Cell {
        return Cell { q: 0, r: 0 };
    }

    fn evaluate_island_to_moor(&mut self) -> IslandId {
        return IslandId(0);
    }

    fn evaluate_ship_to_bombard(&mut self) -> ShipId {
        return ShipId(0);
    }
}
