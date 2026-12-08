use islandtrait::island::{Island, IslandInit, IslandResponse, MoorResponse};
use islandtrait::types::{Clue, Round, ShipId};

// time each ship has to wait for getting clue
const WAIT_TIME: [u32; 4] = [12, 6, 3, 1];

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
struct ShipRecord {
    ship_id: ShipId,
    island_answers: usize,
    wait_rounds: u32,
    is_moored: bool,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ClionsIsland01 {
    clues: [Clue; 4],
    records: Vec<ShipRecord>,
}

// implementation of trait Island for my island
impl Island for ClionsIsland01 {
    fn new(init: IslandInit) -> Self
    where
        Self: Sized,
    {
        let original = init.clue;
        let archipelago_radius = init.params.archipelago_radius;
        let off_clue = [9, 6, 3, 0]; // how much clue weakened
        let mut clues = [original; 4];
        for clue in 0..4 {
            let mut ambiguity = off_clue[clue];
            while ambiguity > 0 {
                if let Ok(w) = original.weaken(archipelago_radius, ambiguity) {
                    clues[clue] = w;
                    break;
                }
                ambiguity -= 1;
            }
        }
        Self {
            clues,
            records: Vec::new(),
        }
    }

    fn ask_clue(&mut self, ship: ShipId) -> IslandResponse {
        for rec in &mut self.records {
            if rec.ship_id != ship {
                continue;
            }
            if rec.island_answers >= 4 {
                return IslandResponse::NothingMore;
            }
            if !rec.is_moored {
                return IslandResponse::Refused;
            }

            let curr_wait = WAIT_TIME[rec.island_answers];
            if rec.wait_rounds >= curr_wait {
                let clue = self.clues[rec.island_answers];
                rec.island_answers += 1;
                rec.wait_rounds = 0;
                return IslandResponse::Respond(clue);
            }
            return IslandResponse::Wait(curr_wait - rec.wait_rounds);
        }
        IslandResponse::Refused
    }

    // fn ask_history(&mut self, _requester: ShipId) -> HistoryResponse {}

    fn can_moor(&self, ship: ShipId) -> MoorResponse {
        let mut c = 0;
        for rec in &self.records {
            if rec.ship_id == ship && (rec.is_moored || rec.island_answers >= 4) {
                return MoorResponse::Refused;
            }
            if rec.is_moored {
                c += 1;
            }
        }
        if c >= 3 {
            MoorResponse::NoBerth
        } else {
            MoorResponse::Accepted
        }
    }

    fn has_more_to_offer(&self, ship: ShipId) -> bool {
        for rec in &self.records {
            if rec.ship_id == ship {
                return rec.island_answers < 4;
            }
        }
        true
    }

    fn is_moored(&self, ship: ShipId) -> bool {
        for rec in &self.records {
            if rec.ship_id == ship {
                return rec.is_moored;
            }
        }
        false
    }

    fn leave_berth(&mut self, ship: ShipId) {
        for rec in &mut self.records {
            if rec.ship_id == ship {
                rec.is_moored = false;
                rec.wait_rounds = 0;
            }
        }
    }

    fn moor(&mut self, ship: ShipId) {
        if self.can_moor(ship) == MoorResponse::Accepted {
            for rec in &mut self.records {
                if rec.ship_id == ship {
                    rec.is_moored = true;
                    rec.wait_rounds = 0;
                    return;
                }
            }
            self.records.push(ShipRecord {
                ship_id: ship,
                wait_rounds: 0,
                island_answers: 0,
                is_moored: true,
            });
        }
    }

    fn remaining_wait(&self, ship: ShipId) -> Option<u32> {
        for rec in &self.records {
            if rec.ship_id == ship {
                if rec.island_answers >= 4 {
                    return None;
                }
                let wait = WAIT_TIME[rec.island_answers];
                if rec.wait_rounds >= wait {
                    return Some(0);
                }
                return Some(wait - rec.wait_rounds);
            }
        }
        Some(WAIT_TIME[0])
    }

    //fn repair_hull(&mut self, _ship: ShipId) -> RepairHullResponse { }

    fn round_advance(&mut self, _round: Round) {
        for rec in &mut self.records {
            if rec.is_moored {
                rec.wait_rounds += 1;
            }
        }
    }
}

// I used claude to check if what tests I wanted to implement cover the issues I wanted to check,
// which were the following:
// I did not generate any code with AI, nor asked it to generate me the plan of test to implement,
// but I check to see if the direction I was going towards is right (tests I was thinking of cover
// some issues)

#[cfg(test)]
mod test {
    use super::ClionsIsland01;
    use super::WAIT_TIME;
    use geometry::Cell;
    use islandtrait::island::{Island, IslandInit, IslandResponse, MoorResponse};
    use islandtrait::types::{Clue, Params, ShipId};

    const RADIUS: u32 = 100;
    const SHIP: ShipId = ShipId(1);
    const CENTER: Cell = Cell { q: 0, r: 0 };
    const CLUE_AREA: Clue = Clue::Within {
        centre: CENTER,
        radius: 3,
    };

    //test to see that with each visit a clue is better, and also to check that a ship after last
    // visit has nothing more to get from island
    #[test]
    fn test1() {
        let mut island = ClionsIsland01::new(IslandInit {
            clue: CLUE_AREA,
            seed: 24112006,
            params: Params::default().with_archipelago_radius(RADIUS),
        });
        let mut clues: Vec<Clue> = Vec::new();
        for _i in 0..4 {
            assert_eq!(island.can_moor(SHIP), MoorResponse::Accepted);
            island.moor(SHIP);
            let rounds = island.remaining_wait(SHIP).unwrap();
            for j in 0..rounds {
                island.round_advance(j);
            }
            let clue: Clue = match island.ask_clue(SHIP) {
                IslandResponse::Respond(clue) => clue,
                _ => panic!("expected clue"),
            };
            island.leave_berth(SHIP);
            clues.push(clue);
        }
        for i in 0..4 {
            let answer = clues[i];
            for cell in CENTER.disc(RADIUS) {
                if CLUE_AREA.holds(cell) && !answer.holds(cell) {
                    panic!("cell {:?} not covered by clue", cell)
                }
            }
        }
        let pairs = [(clues[0], clues[1]), (clues[1], clues[2]), (clues[2], clues[3])];
        for (first, second) in pairs {
            for cell in CENTER.disc(RADIUS) {
                if second.holds(cell) && !first.holds(cell) {
                    panic!("a clue after another cannot hold a cell which is not in first");
                }
            }
        }
        assert_eq!(clues[3], CLUE_AREA);
        if island.has_more_to_offer(SHIP) {
            panic!("island has more to offer after we got full clue, can't happen");
        }
        assert_eq!(island.ask_clue(SHIP), IslandResponse::NothingMore);
        island.moor(SHIP);
        assert_eq!(island.ask_clue(SHIP), IslandResponse::NothingMore)
    }

    // when a ship leaves the island, the rounds waited reset. only rounds when ship is moored are
    // counted. when it leaves again, it resets again and so on
    #[test]
    fn test2() {
        let mut island = ClionsIsland01::new(IslandInit {
            clue: CLUE_AREA,
            seed: 24112006,
            params: Params::default().with_archipelago_radius(RADIUS),
        });
        let time_max = WAIT_TIME[0];
        for i in 0..5 {
            island.round_advance(i)
        }
        assert_eq!(island.remaining_wait(SHIP), Some(time_max));
        island.moor(SHIP);
        for i in 0..5 {
            island.round_advance(i);
            assert_eq!(island.remaining_wait(SHIP), Some(time_max - i - 1));
        }
        island.leave_berth(SHIP);
        assert_eq!(island.remaining_wait(SHIP), Some(time_max));
        for i in 0..5 {
            island.round_advance(i);
        }
        assert_eq!(island.remaining_wait(SHIP), Some(time_max));
        island.moor(SHIP);
        for i in 0..3 {
            island.round_advance(i);
        }
        assert_eq!(island.remaining_wait(SHIP), Some(time_max - 3));
        island.leave_berth(SHIP);
        assert_eq!(island.remaining_wait(SHIP), Some(time_max));
    }

    // in the first visit the ship has to wait and then it gets a weak clue
    #[test]
    fn test3() {
        let mut island = ClionsIsland01::new(IslandInit {
            clue: CLUE_AREA,
            seed: 24112006,
            params: Params::default().with_archipelago_radius(RADIUS),
        });
        island.moor(SHIP);
        assert_eq!(island.ask_clue(SHIP), IslandResponse::Wait(WAIT_TIME[0]));
        for i in 0..WAIT_TIME[0] {
            island.round_advance(i)
        }
        let clue: Clue = match island.ask_clue(SHIP) {
            IslandResponse::Respond(clue) => clue,
            _ => panic!("expected clue"),
        };
        match clue {
            Clue::Within { .. } => {}
            _ => panic!("expected a clue which is Within"),
        }
        for cell in CENTER.disc(RADIUS) {
            if CLUE_AREA.holds(cell) && !clue.holds(cell) {
                panic!("some cell not covered by clue")
            }
        }
        assert_ne!(clue, CLUE_AREA, "the first clue not weakened");
    }

    // leaving the island reset wait but how weak the clue is stays the same
    #[test]
    fn test4() {
        let mut island = ClionsIsland01::new(IslandInit {
            clue: CLUE_AREA,
            seed: 24112006,
            params: Params::default().with_archipelago_radius(RADIUS),
        });
        island.moor(SHIP);
        for i in 0..WAIT_TIME[0] {
            island.round_advance(i);
        }
        match island.ask_clue(SHIP) {
            IslandResponse::Respond(_) => {}
            _ => panic!("expected to get clue"),
        };
        island.leave_berth(SHIP);
        island.moor(SHIP);
        assert_eq!(island.ask_clue(SHIP), IslandResponse::Wait(WAIT_TIME[1]));
    }

    // checking if when getting the clue, if it cannot fit the map a stronger clue that fits is
    // given
    #[test]
    fn test5() {
        const TEST_RADIUS: u32 = 12;
        let original = Clue::Nearer {
            a: CENTER,
            b: Cell { q: 3, r: 0 },
        };
        let mut island = ClionsIsland01::new(IslandInit {
            clue: original,
            seed: 24112006,
            params: Params::default().with_archipelago_radius(TEST_RADIUS),
        });
        let mut clues = Vec::new();
        for _i in 0..4 {
            island.moor(SHIP);
            for j in 0..island.remaining_wait(SHIP).unwrap() {
                island.round_advance(j);
            }
            let clue: Clue = match island.ask_clue(SHIP) {
                IslandResponse::Respond(clue) => clue,
                _ => panic!("expected clue"),
            };
            island.leave_berth(SHIP);
            clues.push(clue);
        }
        assert_eq!(
            clues[0],
            Clue::Nearer {
                a: CENTER,
                b: Cell { q: 12, r: 0 }
            }
        ); // first clue given should fit
        let pairs = [(clues[0], clues[1]), (clues[1], clues[2]), (clues[2], clues[3])];
        for (first, second) in pairs {
            for cell in CENTER.disc(TEST_RADIUS) {
                if second.holds(cell) && !first.holds(cell) {
                    panic!("a clue after another cannot hold a cell which is weaker");
                }
            }
        }
        assert_eq!(clues[3], original);
    }

    // cannot moor another ship if maximum capacity is reached
    #[test]
    fn test6() {
        let mut island = ClionsIsland01::new(IslandInit {
            clue: CLUE_AREA,
            seed: 24112006,
            params: Params::default().with_archipelago_radius(RADIUS),
        });
        for i in 1..4 {
            island.moor(ShipId(i))
        }
        assert_eq!(island.can_moor(ShipId(4)), MoorResponse::NoBerth);
        island.leave_berth(ShipId(1));
        assert_eq!(island.can_moor(ShipId(4)), MoorResponse::Accepted);
    }

    // a ship that is moored fails to moor again when trying
    #[test]
    fn test7() {
        let mut island = ClionsIsland01::new(IslandInit {
            clue: CLUE_AREA,
            seed: 24112006,
            params: Params::default().with_archipelago_radius(RADIUS),
        });
        island.moor(SHIP);
        assert_eq!(island.can_moor(SHIP), MoorResponse::Refused);
        for i in 0..5 {
            island.round_advance(i);
        }
        assert_eq!(island.can_moor(SHIP), MoorResponse::Refused);
        island.moor(SHIP);
        assert_eq!(island.remaining_wait(SHIP), Some(WAIT_TIME[0] - 5));
    }
}
