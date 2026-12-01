//the purpose of this island is ensuring enviroment (remote library ) works
use islandtrait::island::{Island, IslandInit, IslandResponse, MoorResponse};
use islandtrait::types::{Clue, Round, ShipId};

//this island is a prrof of concept, has only clue as data
pub struct ClionsMockupIsland {
    clue: Clue,
}

// implementation of methods from the Island trait
impl Island for ClionsMockupIsland {
    fn new(init: IslandInit) -> Self {
        Self { clue: init.clue }
    }

    fn can_moor(&self, _ship: ShipId) -> MoorResponse {
        MoorResponse::Accepted
    }

    fn moor(&mut self, _ship: ShipId) {}

    fn is_moored(&self, _ship: ShipId) -> bool {
        false
    }

    fn leave_berth(&mut self, _ship: ShipId) {}

    fn ask_clue(&mut self, _ship: ShipId) -> IslandResponse {
        IslandResponse::Respond(self.clue)
    }

    fn remaining_wait(&self, _ship: ShipId) -> Option<u32> {
        Some(0)
    }

    fn has_more_to_offer(&self, _ship: ShipId) -> bool {
        true
    }

    fn round_advance(&mut self, _round: Round) {}
}

//these get ran on cargo test
#[cfg(test)]
mod tests {
    use super::*;
    use geometry::Cell;
    use islandtrait::types::Params;

    #[test]
    fn gives_its_clue_when_asked() {
        // sample clue: radius 4 cells from the center of the board
        let clue = Clue::Within {
            centre: Cell { q: 0, r: 0 },
            radius: 4,
        };

        //initializing mockup island with our previously created clue, for now the seed is hardcoded
        let mut island = ClionsMockupIsland::new(IslandInit {
            clue: clue,
            seed: 42,
            params: Params::default(),
        });

        //is the clue the island gives out == to the clue we just made and passed?
        assert_eq!(island.ask_clue(ShipId(0)), IslandResponse::Respond(clue));
    }
}
