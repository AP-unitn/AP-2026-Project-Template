// ship decisions in a round

use geometry::Cell;
use shared::{IslandId, ShipId};

#[derive(Debug, Clone, Hash, PartialEq, Eq, Copy)]
pub enum Decision {
    Move(Cell),
    Moor(IslandId),
    AskClue,
    Bombard(ShipId),
    Declare,
    Hold, /* ProposeAlliance(ShipId),
           * AcceptAlliance(ShipId),
           * BreakAlliance */
}

// other 3 to be done when we decide on how it will work
