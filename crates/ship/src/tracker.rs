// remember the places where the treasure can be

use clues::Clue;
use geometry::{Cell, DefaultMap, Map, Terrain};

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Tracker {
    possibilities: Vec<Cell>,
}
//sees if a cell can hold treasure
fn possible(map: &DefaultMap, cell: Cell) -> bool {
    if map.terrain(cell) != Some(Terrain::Clear) {
        return false;
    }
    for neighbour in cell.neighbours() {
        if map.is_land(neighbour) {
            return false;
        }
    }
    for corner in map.corners() {
        if cell.distance(corner) <= 1 {
            return false;
        }
    }
    true
}

impl Tracker {
    pub fn new(map: &DefaultMap) -> Self {
        let center = Cell { q: 0, r: 0 };
        let mut possibilities = Vec::new();
        for cell in center.disc(map.radius()) {
            if possible(map, cell) {
                possibilities.push(cell);
            }
        }
        Self { possibilities }
    }
    pub fn possibilities(&self) -> &Vec<Cell> {
        &self.possibilities
    }
    // true clue from island removes cells no longer good
    pub fn use_clue(&mut self, clue: Clue) {
        let mut res = Vec::new();
        for &cell in &self.possibilities {
            if clue.holds(cell) {
                res.push(cell);
            }
        }
        self.possibilities = res;
    }
    // checks if clue removes all possibilities
    // @team, this can be used to check if ships tell the truth, although by bad luck not always works
    pub fn posslie(&self, clue: Clue) -> bool {
        for &cell in &self.possibilities {
            if clue.holds(cell) {
                return false;
            }
        }
        true
    }
    // remove a cell manually
    pub fn remove(&mut self, wrong: Cell) {
        let mut res = Vec::new();
        for &cell in &self.possibilities {
            if cell != wrong {
                res.push(cell);
            }
        }
        self.possibilities = res;
    }
    // treasure pos, when one left
    pub fn treasure(&self) -> Option<Cell> {
        if self.possibilities.len() == 1 {
            return Some(self.possibilities[0]);
        }
        None
    }
}

#[cfg(test)]
mod test {
    use super::Tracker;
    use clues::Clue;
    use geometry::{Cell, DefaultMap, Terrain};

    const RADIUS: u32 = 10;
    const CENTER: Cell = Cell { q: 0, r: 0 };
    const EAST_1: Cell = Cell { q: 1, r: 0 };
    const EAST_2: Cell = Cell { q: 2, r: 0 };

    // clear water everywhere else
    fn sea(not_sea: &[Cell], terrain: Terrain) -> DefaultMap {
        let mut cells = Vec::new();
        for cell in CENTER.disc(RADIUS) {
            if not_sea.contains(&cell.clone()) {
                cells.push((cell, terrain));
            } else {
                cells.push((cell, Terrain::Clear));
            }
        }
        DefaultMap::try_new(RADIUS, cells).unwrap()
    }

    // an island clue keeps only the cells where valid
    #[test]
    fn test1() {
        let mut tracker = Tracker::new(&sea(&[], Terrain::Clear));
        tracker.use_clue(Clue::Within {
            centre: CENTER,
            radius: 1,
        });
        assert_eq!(tracker.possibilities().len(), 7);
        assert_eq!(tracker.treasure(), None);
    }

    // two clues combination, treasure reported if one cell left
    #[test]
    fn test2() {
        let mut tracker = Tracker::new(&sea(&[], Terrain::Clear));
        tracker.use_clue(Clue::Within {
            centre: CENTER,
            radius: 1,
        });
        tracker.use_clue(Clue::Nearer { a: EAST_1, b: CENTER });
        assert_eq!(tracker.treasure(), Some(EAST_1));
    }

    // clue that is possible doesn t get flagged as lie
    #[test]
    fn test3() {
        let tracker = Tracker::new(&sea(&[], Terrain::Clear));
        assert!(!tracker.posslie(Clue::Within {
            centre: CENTER,
            radius: 0
        }));
    }

    // see if cell removal works
    #[test]
    fn test4() {
        let mut tracker = Tracker::new(&sea(&[], Terrain::Clear));
        tracker.remove(CENTER);
        assert!(!tracker.possibilities().contains(&CENTER));
        assert_eq!(tracker.possibilities().len(), 331 - 6 - 18 - 1);
        // 331 total cells, 6 corners, 18 adj to corner, 1 removed
    }

    // treasure can t be in corner or next to corner
    #[test]
    fn test5() {
        let tracker = Tracker::new(&sea(&[], Terrain::Clear));
        assert_eq!(tracker.possibilities().len(), 331 - 6 - 18);
        assert!(!tracker.possibilities().contains(&Cell { q: 10, r: 0 }));
        assert!(!tracker.possibilities().contains(&Cell { q: 9, r: 0 }));
        assert!(tracker.possibilities().contains(&Cell { q: 8, r: 0 }));
        // 331 total cells, 6 corners, 18 adj to corner
    }

    // treasure can t be where a rock is
    #[test]
    fn test6() {
        let tracker = Tracker::new(&sea(&[CENTER], Terrain::Rock));
        assert!(!tracker.possibilities().contains(&CENTER));
        assert!(tracker.possibilities().contains(&EAST_1));
    }

    // treasure can t be on land or next to it
    #[test]
    fn test7() {
        let tracker = Tracker::new(&sea(&[CENTER], Terrain::Cliff));
        assert!(!tracker.possibilities().contains(&CENTER));
        assert!(!tracker.possibilities().contains(&EAST_1));
        assert!(tracker.possibilities().contains(&EAST_2));
    }

    // a fake clue is checked and doesn t modify the tracker s possibilities
    #[test]
    fn test8() {
        let mut tracker = Tracker::new(&sea(&[], Terrain::Clear));
        tracker.use_clue(Clue::Within {
            centre: CENTER,
            radius: 1,
        });
        assert!(tracker.posslie(Clue::Beyond {
            centre: CENTER,
            radius: 1
        }));
        assert_eq!(tracker.possibilities.len(), 7);
    }
}
