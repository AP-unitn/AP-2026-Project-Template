use common::islandtrait::island::{
    Island, IslandInit, IslandResponse, MoorResponse, OptionalServiceResponse, RepairHullResponse,
};
use common::islandtrait::types::{Clue, Round, ShipId};
use std::collections::{BTreeMap, BTreeSet};

const BERTHS: usize = 3;

/// Second Island of In Rust We T(rust) :D

#[derive(Debug)]
pub struct InRustWeTrust2 {
    clue: Clue,
    moored: BTreeSet<ShipId>,
    waiting: BTreeMap<ShipId, u32>,
    served_full: BTreeSet<ShipId>,
    hull_strength: u32,
}

impl InRustWeTrust2 {
    /// Rounds that this specific Ship must stay moored before being answered.
    // superduperiperprovvisorio
    fn wait_for(ship: ShipId) -> u32 {
        1 + u32::from(ship.0 % 3)
    }
}

impl Island for InRustWeTrust2 {
    fn new(init: IslandInit) -> Self {
        Self {
            clue: init.clue,
            moored: BTreeSet::new(),
            waiting: BTreeMap::new(),
            served_full: BTreeSet::new(),
            hull_strength: init.params.hull_strength,
        }
    }

    fn repair_hull(&mut self, ship: ShipId) -> RepairHullResponse {
        if !self.moored.contains(&ship) {
            return OptionalServiceResponse::Refused;
        }

        OptionalServiceResponse::Accepted(self.hull_strength)
    }

    //TODO: fix the wait thing since i want it to change based the ship id
    fn moor(&mut self, ship: ShipId) {
        //it returns a bool not (), so it checks weather the ship is already moored

        if self.moored.insert(ship) {
            //the ship is added to the "waitlist" to get the actual clue

            self.waiting.insert(ship, Self::wait_for(ship));
        }
    }

    fn can_moor(&self, ship: ShipId) -> MoorResponse {
        if self.moored.contains(&ship) || self.moored.len() < BERTHS {
            MoorResponse::Accepted
        } else {
            MoorResponse::NoBerth
        }
    }

    fn is_moored(&self, ship: ShipId) -> bool {
        self.moored.contains(&ship)
    }

    fn leave_berth(&mut self, ship: ShipId) {
        self.moored.remove(&ship);
        self.waiting.remove(&ship);
    }

    //TODO: I'll change this I promise
    fn ask_clue(&mut self, ship: ShipId) -> IslandResponse {
        if self.served_full.contains(&ship) {
            return IslandResponse::NothingMore;
        }
        if !self.moored.contains(&ship) {
            return IslandResponse::Refused;
        }

        match self.waiting.get(&ship).copied().unwrap_or(0) {
            0 => {
                self.served_full.insert(ship);
                IslandResponse::Respond(self.clue)
            }
            n => IslandResponse::Wait(n),
        }
    }

    fn remaining_wait(&self, ship: ShipId) -> Option<u32> {
        if self.served_full.contains(&ship) {
            return None;
        }
        self.waiting.get(&ship).copied()
    }

    fn has_more_to_offer(&self, ship: ShipId) -> bool {
        !self.served_full.contains(&ship)
    }

    fn round_advance(&mut self, _round: Round) {
        for (ship, left) in &mut self.waiting {
            if self.moored.contains(ship) {
                *left = left.saturating_sub(1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::clues::{Axis, Bound};
    use common::islandtrait::types::Params;

    const CLUE: Clue = Clue::HalfPlane {
        axis: Axis::Q,
        bound: Bound::AtLeast(1),
    };

    fn island() -> InRustWeTrust2 {
        InRustWeTrust2::new(IslandInit {
            clue: CLUE,
            seed: 42,
            params: Params::default(),
        })
    }

    // Moors the ship and lets its whole wait pass.
    fn moor_and_wait(island: &mut InRustWeTrust2, ship: ShipId) {
        island.moor(ship);
        let wait = island.remaining_wait(ship).unwrap_or(0);
        for round in 2..2 + wait {
            island.round_advance(round);
        }
    }

    // The ship waits, then gets the full Clue, then NothingMore.
    #[test]
    fn full_clue_after_waiting_then_nothing_more() {
        let mut island = island();
        let ship = ShipId(0);
        island.moor(ship);
        assert!(matches!(island.ask_clue(ship), IslandResponse::Wait(_)));

        moor_and_wait(&mut island, ship);
        assert_eq!(island.remaining_wait(ship), Some(0));
        assert_eq!(island.ask_clue(ship), IslandResponse::Respond(CLUE));
        assert!(!island.has_more_to_offer(ship));
        assert_eq!(island.ask_clue(ship), IslandResponse::NothingMore);
        assert_eq!(island.remaining_wait(ship), None);
    }

    // Once all berths are taken a new Ship gets NoBerth; leaving frees one.
    #[test]
    fn berths_are_limited_and_freed_on_leave() {
        let mut island = island();
        let ships = [ShipId(0), ShipId(1), ShipId(2), ShipId(3)];
        assert_eq!(ships.len(), BERTHS + 1);
        for &ship in &ships[..BERTHS] {
            island.moor(ship);
        }
        assert_eq!(island.can_moor(ships[BERTHS]), MoorResponse::NoBerth);
        island.leave_berth(ships[0]);
        assert_eq!(island.can_moor(ships[BERTHS]), MoorResponse::Accepted);
    }

    // A moored Ship can always ask to moor again.
    #[test]
    fn already_moored_ship_is_still_accepted() {
        let mut island = island();
        let ships = [ShipId(0), ShipId(1), ShipId(2)];
        for ship in ships {
            island.moor(ship);
        }
        assert_eq!(island.can_moor(ships[0]), MoorResponse::Accepted);
    }

    // can_moor does not moor the Ship.
    #[test]
    fn can_moor_does_not_change_state() {
        let island = island();
        let ship = ShipId(1);
        assert_eq!(island.can_moor(ship), MoorResponse::Accepted);
        assert!(!island.is_moored(ship));
    }

    // A Ship that is not moored is refused the Clue, without panicking.
    #[test]
    fn unmoored_ship_is_refused() {
        let mut island = island();
        assert_eq!(island.ask_clue(ShipId(3)), IslandResponse::Refused);
        island.leave_berth(ShipId(3));
        assert!(island.has_more_to_offer(ShipId(3)));
    }

    // A Ship cannot release the berth of another Ship.
    #[test]
    fn leave_berth_of_another_ship_changes_nothing() {
        let mut island = island();
        let (ship1, ship2) = (ShipId(1), ShipId(2));
        island.moor(ship1);
        island.leave_berth(ship2);
        assert!(island.is_moored(ship1));
        assert!(!island.is_moored(ship2));
    }

    // Two Islands built the same way and given the same calls answer the same.
    #[test]
    fn same_init_and_calls_give_same_results() {
        fn play_script(island: &mut InRustWeTrust2) -> Vec<String> {
            let (a, b, c) = (ShipId(0), ShipId(1), ShipId(2));
            let mut log = Vec::new();
            log.push(format!("{:?}", island.can_moor(a)));
            island.moor(a);
            island.moor(b);
            log.push(format!("{:?}", island.can_moor(c)));
            for round in 2..10 {
                for ship in [a, b, c] {
                    log.push(format!("{:?}", island.ask_clue(ship)));
                    log.push(format!("{:?}", island.remaining_wait(ship)));
                    log.push(format!("{:?}", island.has_more_to_offer(ship)));
                }
                if round == 4 {
                    island.leave_berth(b);
                    island.moor(c);
                }
                island.round_advance(round);
            }
            log
        }
        assert_eq!(play_script(&mut island()), play_script(&mut island()));
    }

    // Leaving before being served throws away the waiting progress.
    #[test]
    fn leaving_resets_waiting_progress() {
        let mut island = island();
        let ship = ShipId(0);
        island.moor(ship);
        let full_wait = island.remaining_wait(ship);
        island.round_advance(2);
        island.leave_berth(ship);
        assert_eq!(island.remaining_wait(ship), None);

        island.moor(ship);
        assert_eq!(island.remaining_wait(ship), full_wait);
    }

    // Rounds that pass while the Ship is at sea do not shorten its wait.
    #[test]
    fn rounds_at_sea_do_not_count() {
        let mut island = island();
        let ship = ShipId(0);
        for round in 2..20 {
            island.round_advance(round);
        }
        island.moor(ship);
        assert_eq!(island.remaining_wait(ship), Some(InRustWeTrust2::wait_for(ship)));
    }

    // One Ship's waiting does not help another Ship.
    #[test]
    fn each_ship_has_its_own_countdown() {
        let mut island = island();
        let (early, late) = (ShipId(0), ShipId(1));
        moor_and_wait(&mut island, early);
        island.moor(late);

        assert_eq!(island.remaining_wait(early), Some(0));
        assert_eq!(island.remaining_wait(late), Some(InRustWeTrust2::wait_for(late)));
        assert_eq!(island.ask_clue(early), IslandResponse::Respond(CLUE));
        assert!(matches!(island.ask_clue(late), IslandResponse::Wait(_)));
    }

    // Read-only methods leave the Island's state unchanged.
    #[test]
    fn read_only_methods_do_not_change_state() {
        let mut island = island();
        island.moor(ShipId(0));
        island.round_advance(2);
        let before = format!("{island:?}");

        for _ in 0..3 {
            for id in 0..6 {
                let ship = ShipId(id);
                let _ = island.can_moor(ship);
                let _ = island.is_moored(ship);
                let _ = island.remaining_wait(ship);
                let _ = island.has_more_to_offer(ship);
            }
        }
        assert_eq!(format!("{island:?}"), before);
    }

    // Unusual call orders (double moor/leave, many rounds, Round::MAX) do not panic.
    #[test]
    fn odd_call_orders_do_not_panic() {
        let mut island = island();
        let ship = ShipId(0);

        island.round_advance(2); // nobody moored

        island.moor(ship);
        let wait = island.remaining_wait(ship);
        island.moor(ship); // moor twice: no reset
        assert_eq!(island.remaining_wait(ship), wait);

        for round in 3..50 {
            island.round_advance(round);
        }
        assert_eq!(island.remaining_wait(ship), Some(0));
        assert_eq!(island.ask_clue(ship), IslandResponse::Respond(CLUE));
        assert_eq!(island.ask_clue(ship), IslandResponse::NothingMore);

        island.leave_berth(ship);
        island.leave_berth(ship); // leave twice
        island.leave_berth(ShipId(5)); // never moored
        island.round_advance(Round::MAX);
    }

    // A served Ship that comes back gets NothingMore.
    #[test]
    fn served_ship_returning_gets_nothing_more() {
        let mut island = island();
        let ship = ShipId(0);
        moor_and_wait(&mut island, ship);
        assert_eq!(island.ask_clue(ship), IslandResponse::Respond(CLUE));
        island.leave_berth(ship);

        assert_eq!(island.can_moor(ship), MoorResponse::Accepted);
        island.moor(ship);
        assert_eq!(island.ask_clue(ship), IslandResponse::NothingMore);
        assert_eq!(island.remaining_wait(ship), None);
        assert!(!island.has_more_to_offer(ship));
    }

    // The Island can be used through the trait object.
    #[test]
    fn works_as_trait_object() {
        let mut island = island();
        let dyn_island: &mut dyn Island = &mut island;
        assert_eq!(dyn_island.can_moor(ShipId(1)), MoorResponse::Accepted);
    }

    ////////

    // Full repair, immediately after mooring, no round needed.
    #[test]
    fn repair_hull_is_full_and_immediate() {
        let mut island = island();
        let ship = ShipId(0);
        island.moor(ship);
        assert_eq!(
            island.repair_hull(ship),
            OptionalServiceResponse::Accepted(Params::default().hull_strength)
        );
    }

    // Every mooring repairs again, also after leaving and coming back.
    #[test]
    fn repair_hull_works_at_every_mooring() {
        let mut island = island();
        let ship = ShipId(0);
        let full = OptionalServiceResponse::Accepted(Params::default().hull_strength);
        island.moor(ship);
        assert_eq!(island.repair_hull(ship), full);
        island.leave_berth(ship);
        island.moor(ship);
        assert_eq!(island.repair_hull(ship), full);
    }

    // A Ship that is not moored is refused.
    #[test]
    fn repair_hull_refused_if_not_moored() {
        let mut island = island();
        let ship = ShipId(0);
        assert_eq!(island.repair_hull(ship), OptionalServiceResponse::Refused);
        island.moor(ship);
        island.leave_berth(ship);
        assert_eq!(island.repair_hull(ship), OptionalServiceResponse::Refused);
    }

    // Repair does not touch the clue countdown.
    #[test]
    fn repair_hull_does_not_touch_clue_wait() {
        let mut island = island();
        let ship = ShipId(0);
        island.moor(ship);
        let before = island.remaining_wait(ship);
        let _ = island.repair_hull(ship);
        assert_eq!(island.remaining_wait(ship), before);
    }
}
