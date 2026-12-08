// getting to a cell

use crate::decision::Decision;
use geometry::{Cell, DefaultMap, Direction, Map, Terrain};
use shared::Round;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

const DIRECTIONS: [Direction; 6] = [
    Direction::East,
    Direction::NorthEast,
    Direction::NorthWest,
    Direction::West,
    Direction::SouthWest,
    Direction::SouthEast,
];

// all wind dir. within 60 rounds, so i think this is a good number for now, can be modified
const MAX_WAIT: u32 = 60;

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

// check if cell is reachable
fn can_enter(map: &DefaultMap, cell: Cell, blocked: &[Cell], allow_rocks: bool) -> bool {
    if blocked.contains(&cell.clone()) {
        return false;
    }
    match map.terrain(cell) {
        Some(Terrain::Clear) => true,
        Some(Terrain::Rock) => allow_rocks,
        _ => false,
    }
}

/*
fn has_route(routes: &[Route], cell: Cell) -> bool{
    for route in routes{
        if route.target == cell{
            return true;
        }
    }
    false
}
*/

//index of route that ends on cell
fn index(routes: &[Route], cell: Cell) -> Option<usize> {
    let mut index = 0;
    while index < routes.len() {
        if routes[index].target == cell {
            return Some(index);
        }
        index += 1;
    }
    None
}

pub fn find_routes(
    map: &DefaultMap,
    from: Cell,
    targets: &[Cell],
    round: Round,
    wind: &dyn Fn(Round) -> Direction,
    blocked: &[Cell],
    allow_rocks: bool,
) -> Vec<Route> {
    let mut best = vec![Route::new(Decision::Hold, from, 0)];
    let mut queue = BinaryHeap::from([Reverse((0, from))]);
    let mut routes = Vec::new();
    while let Some(Reverse((rounds, cell))) = queue.pop() {
        let current = match index(&best, cell) {
            None => continue,
            Some(index) => best[index],
        };
        if rounds > current.rounds {
            continue;
        }
        if targets.contains(&cell) {
            routes.push(current);
            if routes.len() == targets.len() {
                break;
            }
        }
        let cur_round = round + rounds;
        for direction in DIRECTIONS {
            let next = cell.neighbour(direction);
            if !can_enter(map, next, blocked, allow_rocks) {
                continue;
            }
            let mut departure = cur_round;
            // wind against wait
            while departure < cur_round + MAX_WAIT && direction.relative_angle(wind(departure)) == 3 {
                departure += 1;
            }
            if departure == cur_round + MAX_WAIT {
                continue;
            }
            let first_step = if cell != from {
                current.step_one
            } else if departure == round {
                Decision::Move(next)
            } else {
                Decision::Hold
            };
            let route = Route::new(first_step, next, departure - round + 1);
            match index(&best, next) {
                Some(old) if best[old].rounds <= route.rounds => continue,
                Some(old) => best[old] = route,
                None => best.push(route),
            }
            queue.push(Reverse((route.rounds, next)));
        }
    }
    routes
}

#[cfg(test)]
mod test {
    use super::find_routes;
    use crate::decision::Decision;
    use geometry::{Cell, DefaultMap, Direction, Terrain};

    const RADIUS: u32 = 10;
    const CENTER: Cell = Cell { q: 0, r: 0 };
    const EAST_1: Cell = Cell { q: 1, r: 0 };
    const EAST_2: Cell = Cell { q: 2, r: 0 };
    const WEST_1: Cell = Cell { q: -1, r: 0 };
    // cliffs everywhere along center but not west
    const WALLS: [Cell; 5] = [
        Cell { q: 1, r: 0 },
        Cell { q: 1, r: -1 },
        Cell { q: 0, r: -1 },
        Cell { q: -1, r: 1 },
        Cell { q: 0, r: 1 },
    ];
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

    // moving to next xell takes 1 round, e.g when wind behind
    #[test]
    fn test1() {
        let map = sea(&[], Terrain::Clear);
        let routes = find_routes(
            &map,
            CENTER,
            &[Cell { q: 3, r: 0 }],
            1,
            &|_| Direction::East,
            &[],
            false,
        );
        assert_eq!(routes[0].rounds(), 3);
        assert_eq!(routes[0].step_one(), Decision::Move(EAST_1));
    }

    // againts wind it takes double the time
    #[test]
    fn test2() {
        let map = sea(&[], Terrain::Clear);
        let routes = find_routes(
            &map,
            CENTER,
            &[Cell { q: -3, r: 0 }],
            1,
            &|_| Direction::East,
            &[],
            false,
        );
        assert_eq!(routes[0].rounds(), 6);
    }

    // cliff in way makes round longer by one
    #[test]
    fn test3() {
        let map = sea(&[EAST_1], Terrain::Cliff);
        let routes = find_routes(&map, CENTER, &[EAST_2], 1, &|_| Direction::NorthEast, &[], false);
        assert_eq!(routes[0].rounds(), 3);
        assert_ne!(routes[0].step_one(), Decision::Move(EAST_1));
    }

    // rock crossed if allow_rocks true only
    #[test]
    fn test4() {
        let map = sea(&[EAST_1], Terrain::Rock);
        let routes1 = find_routes(&map, CENTER, &[EAST_2], 1, &|_| Direction::East, &[], true);
        let routes2 = find_routes(&map, CENTER, &[EAST_2], 1, &|_| Direction::East, &[], false);
        assert_eq!(routes1[0].rounds(), 2);
        assert_eq!(routes2[0].rounds(), 3);
    }

    // one call to find routes gives route for each target
    #[test]
    fn test5() {
        let map = sea(&[], Terrain::Clear);
        let west_2 = Cell { q: -2, r: 0 };
        let routes = find_routes(&map, CENTER, &[west_2, EAST_2], 1, &|_| Direction::East, &[], false);
        assert_eq!(routes.len(), 2);
        assert_eq!(routes[0].target(), EAST_2);
        assert_eq!(routes[1].target(), west_2);
    }

    // blocked cells never accessed also when allow_rocks true
    #[test]
    fn test6() {
        let map = sea(&[], Terrain::Clear);
        let routes = find_routes(&map, CENTER, &[EAST_2], 1, &|_| Direction::NorthEast, &[EAST_1], true);
        assert_eq!(routes[0].rounds(), 3);
        assert_ne!(routes[0].step_one(), Decision::Move(EAST_1));
    }

    // if we on target don t move more
    #[test]
    fn test7() {
        let map = sea(&[], Terrain::Clear);
        let routes = find_routes(&map, CENTER, &[CENTER], 1, &|_| Direction::East, &[], false);
        assert_eq!(routes[0].rounds(), 0);
        assert_eq!(routes[0].step_one(), Decision::Hold);
    }

    // target surrounded by cliffs no route
    #[test]
    fn test8() {
        let target = Cell { q: 3, r: 0 };
        let mut cliffs = Vec::new();
        for cell in target.neighbours() {
            cliffs.push(cell);
        }
        let map = sea(&cliffs, Terrain::Cliff);
        let routes = find_routes(&map, CENTER, &[target], 1, &|_| Direction::East, &[], false);
        assert!(routes.is_empty());
    }

    // same target twice only one route
    #[test]
    fn test9() {
        let map = sea(&[], Terrain::Clear);
        let routes = find_routes(&map, CENTER, &[EAST_2, EAST_2], 1, &|_| Direction::East, &[], false);
        assert_eq!(routes.len(), 1);
    }

    // no targets no routes
    #[test]
    fn test10() {
        let map = sea(&[], Terrain::Clear);
        let routes = find_routes(&map, CENTER, &[], 1, &|_| Direction::East, &[], false);
        assert!(routes.is_empty());
    }

    // can get there only against wind, so waiting works
    #[test]
    fn test11() {
        let map = sea(&WALLS, Terrain::Cliff);
        let wind = |round| {
            if round < 4 {
                Direction::East
            } else {
                Direction::NorthEast
            }
        };
        let routes = find_routes(&map, CENTER, &[WEST_1], 1, &wind, &[], false);
        assert_eq!(routes[0].step_one(), Decision::Hold);
        assert_eq!(routes[0].rounds(), 4);
    }

    // use the wind in the curr. round
    #[test]
    fn test12() {
        let map = sea(&WALLS, Terrain::Clear);
        let wind = |round| {
            if round < 10 { Direction::West } else { Direction::East }
        };
        let routes = find_routes(&map, CENTER, &[EAST_2], 10, &wind, &[], false);
        assert_eq!(routes[0].rounds(), 2);
        assert_eq!(routes[0].step_one(), Decision::Move(EAST_1));
    }

    // wind doesn t change, stop search, no route
    #[test]
    fn test13() {
        let map = sea(&WALLS, Terrain::Cliff);
        let routes = find_routes(&map, CENTER, &[WEST_1], 1, &|_| Direction::East, &[], false);
        assert!(routes.is_empty());
    }

    // same thing given by same search
    #[test]
    fn test14() {
        let map = sea(&[EAST_1], Terrain::Cliff);
        let targets = [EAST_2, WEST_1];
        let routes1 = find_routes(&map, CENTER, &targets, 1, &|_| Direction::East, &[], false);
        let routes2 = find_routes(&map, CENTER, &targets, 1, &|_| Direction::East, &[], false);
        assert_eq!(routes1, routes2);
    }

    //border cell works, outside map doesn t
    #[test]
    fn test15() {
        let map = sea(&[EAST_1], Terrain::Clear);
        let border = Cell { q: 10, r: 0 };
        let outside = Cell { q: 11, r: 0 };
        let routes = find_routes(&map, CENTER, &[border, outside], 1, &|_| Direction::East, &[], false);
        assert_eq!(routes.len(), 1);
        assert_eq!(routes[0].target(), border);
    }
}
