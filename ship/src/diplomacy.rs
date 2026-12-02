use crate::world::WorldModel;
use shared::ShipId;

#[derive(Debug, Default)]
pub(crate) struct DiplomaticReport {
    pub(crate) danger: bool,
    // TODO: opponent_assessments
    // TODO: suggested_alliance
    // TODO: suggested_messages
    // TODO: policy_constraints
}

#[derive(Debug, Default)]
pub(crate) struct Diplomacy;

impl Diplomacy {
    pub(crate) fn assess(_world: &WorldModel) -> DiplomaticReport {
        DiplomaticReport::default()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum AllianceAdvice {
    None,
    Propose(ShipId),
    Accept(ShipId),
    Break,
}
impl Default for AllianceAdvice {
    fn default() -> Self {
        AllianceAdvice::None
    }
}

struct SenderReputation {
    sender: ShipId,
    claims: u32,
    contradicted: u32,
}
impl SenderReputation {
    fn new(id_barca: ShipId) -> Self {
        Self {
            sender: id_barca,
            claims: 0,
            contradicted: 0,
        }
    }
    fn register_claim(&mut self) {
        self.claims = self.claims + 1;
    }

    fn register_contradiction(&mut self) {
        if self.contradicted < self.claims {
            self.contradicted = self.contradicted + 1;
        }
    }

    fn contradiction_rate(&self) -> Option<f64> {
        if self.claims != 0 {
            let numerator = f64::from(self.contradicted);
            let denominator = f64::from(self.claims);
            Some(numerator / denominator)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_reputation() {
        let sr = SenderReputation::new(ShipId(1));

        assert_eq!(sr.sender, ShipId(1));
        assert_eq!(sr.claims, 0);
        assert_eq!(sr.contradicted, 0);
    }

    #[test]
    fn test_register_claim() {
        let mut sr = SenderReputation::new(ShipId(1));

        sr.register_claim();
        sr.register_claim();
        sr.register_claim();

        assert_eq!(sr.claims, 3);
        assert_eq!(sr.contradicted, 0);
    }
    #[test]
    fn test_register_contradiction() {
        let mut sr = SenderReputation::new(ShipId(1));
        // save the claim
        sr.register_claim();
        sr.register_claim();
        sr.register_claim();

        // save contraddiction
        sr.register_contradiction();
        sr.register_contradiction();
        sr.register_contradiction();

        assert_eq!(sr.claims, 3);
        assert_eq!(sr.contradicted, 3);
    }

    #[test]
    fn test_contradiction_limit() {
        let mut sr = SenderReputation::new(ShipId(1));
        // save the claim
        sr.register_claim();
        sr.register_claim();

        // save contraddiction
        sr.register_contradiction();
        sr.register_contradiction();
        sr.register_contradiction();

        assert_eq!(sr.claims, 2);
        assert_eq!(sr.contradicted, 2);
    }
    #[test]
    fn test_contradiction_rate() {
        let mut sr = SenderReputation::new(ShipId(1));

        assert_eq!(sr.contradiction_rate(), None);

        sr.register_claim();
        sr.register_claim();
        sr.register_claim();
        sr.register_claim();

        assert_eq!(sr.contradiction_rate(), Some(0.0));

        sr.register_contradiction();
        sr.register_contradiction();

        assert_eq!(sr.contradiction_rate(), Some(0.5));

        sr.register_contradiction();
        sr.register_contradiction();

        assert_eq!(sr.contradiction_rate(), Some(1.0));
    }
}
