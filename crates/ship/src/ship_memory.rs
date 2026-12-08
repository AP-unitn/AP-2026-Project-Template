// as the name suggests, ship memory :)
use clues::Clue;
use geometry::Cell;
use shared::IslandId;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ShipMemory {
    position: Cell,
    hull: u32,
    moored_island: Option<IslandId>,
    clues: Vec<Clue>,
    visited_islands: Vec<IslandId>,
}

impl ShipMemory {
    pub fn new(position: Cell, hull: u32) -> Self {
        Self {
            position,
            hull,
            moored_island: None,
            clues: Vec::new(),
            visited_islands: Vec::new(),
        }
    }

    pub fn position(&self) -> Cell {
        self.position
    }
    pub fn set_position(&mut self, position: Cell) {
        self.position = position;
    }

    pub fn hull(&self) -> u32 {
        self.hull
    }
    pub fn set_hull(&mut self, hull: u32) {
        self.hull = hull;
    }

    pub fn moored_island(&self) -> Option<IslandId> {
        self.moored_island
    }
    pub fn set_moored_island(&mut self, moored_island: Option<IslandId>) {
        self.moored_island = moored_island;
    }

    pub fn clues(&self) -> &Vec<Clue> {
        &self.clues
    }
    pub fn add_clue(&mut self, clue: Clue) {
        if !self.clues().contains(&clue.clone()) {
            self.clues.push(clue);
        }
    }

    pub fn visited_islands(&self) -> &Vec<IslandId> {
        &self.visited_islands
    }

    pub fn add_visited_islands(&mut self, island: IslandId) {
        if !self.visited_islands().contains(&island.clone()) {
            self.visited_islands.push(island);
        }
    }
}
