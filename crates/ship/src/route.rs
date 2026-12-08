// getting to a cell
use crate::decision::Decision;
use geometry::Cell;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) struct Route {
    step_one: Decision,
    target: Cell,
    rounds: u32,
}

impl Route {
    pub fn new(step_one: Decision, target: Cell, rounds: u32) -> Self {
        Self {
            step_one,
            target,
            rounds,
        }
    }

    pub fn step_one(&self) -> Decision {
        self.step_one
    }

    pub fn target(&self) -> Cell {
        self.target
    }

    pub fn rounds(&self) -> u32 {
        self.rounds
    }
}
