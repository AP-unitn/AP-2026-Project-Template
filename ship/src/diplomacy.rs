use crate::world::WorldModel;
use shared::ShipId;
use std::collections::BTreeMap;

#[derive(Debug, Default)]
pub(crate) struct DiplomaticReport {
    pub(crate) danger: bool,
    // TODO: opponent_assessments
    // TODO: suggested_alliance// fatto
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

// second part
struct Reputation {
    reputation: BTreeMap<ShipId, SenderReputation>,
}

impl Reputation {
    fn new() -> Self {
        Self {
            reputation: BTreeMap::new(),
        }
    }
    fn register_claim(&mut self, sender: ShipId) {
        if let Some(result) = self.reputation.get_mut(&sender) {
            result.register_claim();
        } else {
            let mut struttura = SenderReputation::new(sender);
            struttura.register_claim();
            self.reputation.insert(sender, struttura);
        }
    }
    fn register_contradiction(&mut self, sender: ShipId) {
        if let Some(result) = self.reputation.get_mut(&sender) {
            result.register_contradiction();
        }
    }
    fn get_reputation(&self, sender: ShipId) -> Option<&SenderReputation> {
        // option sender reputation
        self.reputation.get(&sender)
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

    #[test]
    fn test_empty_reputation() {
        let repudation_nuova = Reputation::new();
        assert!(repudation_nuova.reputation.is_empty());
    }

    #[test]
    fn test_register_new_sender() {
        let mut rep = Reputation::new();

        rep.register_claim(ShipId(1));

        assert_eq!(rep.reputation.len(), 1);

        let sr = rep.get_reputation(ShipId(1)).expect("Sender should exist");

        assert_eq!(sr.claims, 1);
        assert_eq!(sr.contradicted, 0);
    }
    #[test]
    fn test_register_existing_sender() {
        let mut rep = Reputation::new();

        rep.register_claim(ShipId(1));
        rep.register_claim(ShipId(1));
        rep.register_claim(ShipId(1));

        assert_eq!(rep.reputation.len(), 1);

        let sr = rep.get_reputation(ShipId(1)).expect("Sender should exist");

        assert_eq!(sr.claims, 3);
        assert_eq!(sr.contradicted, 0);
    }
    #[test]
    fn test_multiple_senders() {
        let mut rep = Reputation::new();

        rep.register_claim(ShipId(1));
        rep.register_claim(ShipId(1));
        rep.register_claim(ShipId(1));

        rep.register_claim(ShipId(2));
        rep.register_claim(ShipId(2));

        rep.register_claim(ShipId(3));

        assert_eq!(rep.reputation.len(), 3);

        let sr1 = rep.get_reputation(ShipId(1)).expect("Sender should exist");

        assert_eq!(sr1.claims, 3);
        assert_eq!(sr1.contradicted, 0);

        let sr2 = rep.get_reputation(ShipId(2)).expect("Sender should exist");

        assert_eq!(sr2.claims, 2);
        assert_eq!(sr2.contradicted, 0);

        let sr3 = rep.get_reputation(ShipId(3)).expect("Sender should exist");

        assert_eq!(sr3.claims, 1);
        assert_eq!(sr3.contradicted, 0);
    }
    #[test]
    fn test_unknown_sender() {
        let mut rep = Reputation::new();

        rep.register_claim(ShipId(1));

        assert_eq!(rep.reputation.len(), 1);

        let sr1 = rep.get_reputation(ShipId(2));
        assert!(sr1.is_none());
    }
    #[test]
    fn test_contradiction_unknown_sender() {
        let mut rep = Reputation::new();

        rep.register_contradiction(ShipId(1));

        assert_eq!(rep.reputation.len(), 0);
    }
    #[test]
    fn test_sender_contradiction() {
        let mut rep = Reputation::new();

        rep.register_claim(ShipId(1));
        rep.register_claim(ShipId(1));
        rep.register_claim(ShipId(1));

        rep.register_claim(ShipId(2));
        rep.register_claim(ShipId(2));

        rep.register_contradiction(ShipId(1));
        rep.register_contradiction(ShipId(1));

        let sr1 = rep.get_reputation(ShipId(1)).expect("Sender should exist");
        let sr2 = rep.get_reputation(ShipId(2)).expect("Sender should exist");
        assert_eq!(sr1.claims, 3);
        assert_eq!(sr1.contradicted, 2);
        assert_eq!(sr2.claims, 2);
        assert_eq!(sr2.contradicted, 0);
    }
}
