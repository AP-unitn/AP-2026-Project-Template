use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PersonalityTraitType {
    Aggression,
    Defensiveness,
    RiskTolerance,
    ClueSeeking,
    Exploration,
    TerritorialControl,
    Cooperation,
    Opportunism,
    Caution,
    Adaptability,
}

#[derive(Debug, Clone, Copy)]
pub struct PersonalityTrait {
    pub trait_type: PersonalityTraitType,
    pub value: f64,
}

#[derive(Debug, Clone)]
pub struct PersonalityTraits {
    pub traits: Vec<PersonalityTrait>,
}

impl PersonalityTraits {
    pub fn get(&self, trait_type: PersonalityTraitType) -> Option<f64> {
        self.traits.iter().find(|t| t.trait_type == trait_type).map(|t| t.value)
    }

    pub fn get_types(&self) -> Vec<PersonalityTraitType> {
        self.traits.iter().map(|t| t.trait_type).collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActionType {
    Move,
    Moor,
    AskClue,
    Bombard,
    ProposeAlliance,
    AcceptAlliance,
    BreakAlliance,
    Declare,
    Hold,
}

pub struct ActionPersonalityMap {
    pub map: HashMap<ActionType, PersonalityTraits>,
}

impl ActionPersonalityMap {
    pub fn new() -> Self {
        let mut map = HashMap::new();

        // Movement: defensiveness, clue_seeking, exploration,
        // territorial_control, caution, adaptability
        map.insert(
            ActionType::Move,
            PersonalityTraits {
                traits: vec![
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Defensiveness,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::ClueSeeking,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Exploration,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::TerritorialControl,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Caution,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Adaptability,
                        value: 1.0,
                    },
                ],
            },
        );

        // Moor: defensiveness, clue_seeking, exploration,
        // territorial_control, caution
        map.insert(
            ActionType::Moor,
            PersonalityTraits {
                traits: vec![
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Defensiveness,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::ClueSeeking,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Exploration,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::TerritorialControl,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Caution,
                        value: 1.0,
                    },
                ],
            },
        );

        // AskClue: clue_seeking, cooperation, opportunism, caution
        map.insert(
            ActionType::AskClue,
            PersonalityTraits {
                traits: vec![
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::ClueSeeking,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Cooperation,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Opportunism,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Caution,
                        value: 1.0,
                    },
                ],
            },
        );

        // Bombard: aggression, risk_tolerance, territorial_control,
        // opportunism, caution, adaptability
        map.insert(
            ActionType::Bombard,
            PersonalityTraits {
                traits: vec![
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Aggression,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::RiskTolerance,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::TerritorialControl,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Opportunism,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Caution,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Adaptability,
                        value: 1.0,
                    },
                ],
            },
        );

        // ProposeAlliance: cooperation, opportunism, caution, adaptability
        map.insert(
            ActionType::ProposeAlliance,
            PersonalityTraits {
                traits: vec![
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Cooperation,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Opportunism,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Caution,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Adaptability,
                        value: 1.0,
                    },
                ],
            },
        );

        // AcceptAlliance: defensiveness, cooperation, opportunism, caution
        map.insert(
            ActionType::AcceptAlliance,
            PersonalityTraits {
                traits: vec![
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Defensiveness,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Cooperation,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Opportunism,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Caution,
                        value: 1.0,
                    },
                ],
            },
        );

        // BreakAlliance: aggression, risk_tolerance, cooperation,
        // opportunism, adaptability
        map.insert(
            ActionType::BreakAlliance,
            PersonalityTraits {
                traits: vec![
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Aggression,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::RiskTolerance,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Cooperation,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Opportunism,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Adaptability,
                        value: 1.0,
                    },
                ],
            },
        );

        // Declare: aggression, risk_tolerance, territorial_control,
        // opportunism, caution
        map.insert(
            ActionType::Declare,
            PersonalityTraits {
                traits: vec![
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Aggression,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::RiskTolerance,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::TerritorialControl,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Opportunism,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Caution,
                        value: 1.0,
                    },
                ],
            },
        );

        // Hold: defensiveness, risk_tolerance, caution, adaptability
        map.insert(
            ActionType::Hold,
            PersonalityTraits {
                traits: vec![
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Defensiveness,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::RiskTolerance,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Caution,
                        value: 1.0,
                    },
                    PersonalityTrait {
                        trait_type: PersonalityTraitType::Adaptability,
                        value: 1.0,
                    },
                ],
            },
        );

        Self { map }
    }
}

pub struct Result {
    pub action_type: ActionType,
    pub value: f64,
}

pub struct EvaluatedResults {
    pub results: Vec<Result>,
}

impl EvaluatedResults {
    pub fn new() -> Self {
        Self {
            results: vec![
                Result {
                    action_type: ActionType::Move,
                    value: 0.0,
                },
                Result {
                    action_type: ActionType::Moor,
                    value: 0.0,
                },
                Result {
                    action_type: ActionType::AskClue,
                    value: 0.0,
                },
                Result {
                    action_type: ActionType::Bombard,
                    value: 0.0,
                },
                Result {
                    action_type: ActionType::ProposeAlliance,
                    value: 0.0,
                },
                Result {
                    action_type: ActionType::AcceptAlliance,
                    value: 0.0,
                },
                Result {
                    action_type: ActionType::BreakAlliance,
                    value: 0.0,
                },
                Result {
                    action_type: ActionType::Declare,
                    value: 0.0,
                },
                Result {
                    action_type: ActionType::Hold,
                    value: 0.0,
                },
            ],
        }
    }

    pub fn set(&mut self, action: ActionType, value: f64) {
        if let Some(result) = self.results.iter_mut().find(|r| r.action_type == action) {
            result.value = value;
        }
    }

    pub fn get(&self, action: ActionType) -> Option<f64> {
        self.results.iter().find(|r| r.action_type == action).map(|r| r.value)
    }
}

pub struct ChoosenResults {
    pub results: Vec<Result>,
}

impl ChoosenResults {
    pub fn new() -> Self {
        Self {
            results: vec![
                Result {
                    action_type: ActionType::Move,
                    value: 0.0,
                },
                Result {
                    action_type: ActionType::Moor,
                    value: 0.0,
                },
                Result {
                    action_type: ActionType::AskClue,
                    value: 0.0,
                },
                Result {
                    action_type: ActionType::Bombard,
                    value: 0.0,
                },
                Result {
                    action_type: ActionType::ProposeAlliance,
                    value: 0.0,
                },
                Result {
                    action_type: ActionType::AcceptAlliance,
                    value: 0.0,
                },
                Result {
                    action_type: ActionType::BreakAlliance,
                    value: 0.0,
                },
                Result {
                    action_type: ActionType::Declare,
                    value: 0.0,
                },
                Result {
                    action_type: ActionType::Hold,
                    value: 0.0,
                },
            ],
        }
    }

    pub fn set(&mut self, action: ActionType, value: f64) {
        if let Some(result) = self.results.iter_mut().find(|r| r.action_type == action) {
            result.value = value;
        }
    }

    pub fn get(&self, action: ActionType) -> Option<f64> {
        self.results.iter().find(|r| r.action_type == action).map(|r| r.value)
    }
}
