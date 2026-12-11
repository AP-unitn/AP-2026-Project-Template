use crate::decision;
use crate::magi_system::balthasar::Balthasar;
use crate::magi_system::casper::Casper;
use crate::magi_system::magi::Magi;
use crate::magi_system::melchior::Melchior;

use crate::magi_system::results_personalities::*;

use geometry::Cell;
use shared::{IslandId, ShipId};

pub struct Controller {
    mel: Melchior,
    cas: Casper,
    bal: Balthasar,
}

impl Controller {
    pub fn new() -> Self {
        Self {
            mel: Melchior::new(),
            cas: Casper::new(),
            bal: Balthasar::new(),
        }
    }

    fn calculate_action(&mut self) -> ActionType {
        let (mel_res, cas_res, bal_res) = std::thread::scope(|s| {
            let mel = s.spawn(|| {
                self.mel.make_decision();
                return self.mel.evaluate_action_type();
            });

            let cas = s.spawn(|| {
                self.cas.make_decision();
                return self.cas.evaluate_action_type();
            });

            let bal = s.spawn(|| {
                self.bal.make_decision();
                return self.bal.evaluate_action_type();
            });

            (mel.join().unwrap(), cas.join().unwrap(), bal.join().unwrap())
        });

        let mut total_res = EvaluatedResults::new();

        for item in mel_res
            .results
            .iter()
            .chain(cas_res.results.iter())
            .chain(bal_res.results.iter())
        {
            let current = total_res.get(item.action_type).unwrap();
            total_res.set(item.action_type, current + item.value);
        }

        total_res.results.sort_by(|a, b| b.value.partial_cmp(&a.value).unwrap());

        return total_res.results[0].action_type;
    }

    fn calculate_cell_move(&mut self) -> Cell {
        return Cell { q: 0, r: 0 };
    }

    fn calcualte_island_moor(&mut self) -> IslandId {
        return IslandId(0);
    }

    fn calcualte_ship_bombard(&mut self) -> ShipId {
        return ShipId(0);
    }

    pub fn get_optimal_move(&mut self) -> decision::Decision {
        let decided_action = self.calculate_action();

        match decided_action {
            ActionType::AskClue => {
                return decision::Decision::AskClue;
            }
            ActionType::Hold => {
                return decision::Decision::Hold;
            }
            ActionType::Declare => {
                return decision::Decision::Declare;
            }
            ActionType::Move => {
                return decision::Decision::Move(self.calculate_cell_move());
            }
            ActionType::Moor => {
                return decision::Decision::Moor(self.calcualte_island_moor());
            }
            ActionType::Bombard => {
                return decision::Decision::Bombard(self.calcualte_ship_bombard());
            }
            ActionType::AcceptAlliance => {
                return decision::Decision::Hold;
            }
            ActionType::BreakAlliance => {
                return decision::Decision::Hold;
            }
            ActionType::ProposeAlliance => {
                return decision::Decision::Hold;
            }
        }
    }
}
