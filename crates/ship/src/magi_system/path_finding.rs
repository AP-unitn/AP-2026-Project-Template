use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use geometry::{Cell, DefaultMap, Direction, Map, Terrain};
use shared::IslandId;
use wind::wind_at;

const DIRECTIONS: [Direction; 6] = [
    Direction::East,
    Direction::NorthEast,
    Direction::NorthWest,
    Direction::West,
    Direction::SouthWest,
    Direction::SouthEast,
];

const MAX_ROUNDS: u32 = 200;

pub struct MovementStep {
    pub next_cell: Cell,
    pub current_cell: Cell,
    pub movement_direction: Direction,
}

/// Returns the direction opposite to the given direction.
fn opposite(direction: Direction) -> Direction {
    match direction {
        Direction::East => Direction::West,
        Direction::NorthEast => Direction::SouthWest,
        Direction::NorthWest => Direction::SouthEast,
        Direction::West => Direction::East,
        Direction::SouthWest => Direction::NorthEast,
        Direction::SouthEast => Direction::NorthWest,
    }
}

pub fn find_path(map: &impl Map, start: Cell, target: Cell, seed: u64, start_round: u32) -> Option<Vec<MovementStep>> {
    // Both the starting and target cells must be traversable.
    if map.terrain(start) != Some(Terrain::Clear) || map.terrain(target).is_none() {
        return None;
    }

    if start == target {
        return Some(Vec::new());
    }

    if start_round >= MAX_ROUNDS {
        return None;
    }

    // State: (cell coordinates, round).
    type State = (i32, i32, u32);

    let start_state: State = (start.q, start.r, start_round);

    // Priority queue: (estimated total cost, cost so far, q, r).
    let mut open_set = BinaryHeap::new();

    open_set.push(Reverse((start.distance(target), 0, start.q, start.r)));

    // Stores the previous state and the direction used to reach each state.
    let mut came_from: HashMap<State, (State, Direction)> = HashMap::new();

    // Prevents adding the same state to the queue more than once.
    let mut discovered = std::collections::HashSet::new();
    discovered.insert(start_state);

    while let Some(Reverse((_, cost, q, r))) = open_set.pop() {
        let current_cell = Cell { q, r };
        let current_round = start_round + cost;

        let current_state = (q, r, current_round);

        // Destination reached.
        if current_cell == target {
            let mut path = Vec::new();
            let mut state = current_state;

            // Reconstruct the path backwards.
            while state != start_state {
                let (previous_state, direction) = came_from[&state];

                let previous_cell = Cell {
                    q: previous_state.0,
                    r: previous_state.1,
                };

                let next_cell = Cell { q: state.0, r: state.1 };

                path.push(MovementStep {
                    current_cell: previous_cell,
                    next_cell,
                    movement_direction: direction,
                });

                state = previous_state;
            }

            path.reverse();
            return Some(path);
        }

        // No more movements are possible after the final round.
        if current_round >= MAX_ROUNDS {
            continue;
        }

        // Determine the wind for the current movement.
        let wind_direction = wind_at(seed, current_round);
        let forbidden_direction = opposite(wind_direction);

        // Explore all six neighbouring cells.
        for direction in DIRECTIONS {
            // Moving directly against the wind is forbidden.
            if direction == forbidden_direction {
                continue;
            }

            let next_cell = current_cell.neighbour(direction);

            // Ships can only enter clear terrain.
            // The target can have any terrain, but intermediate cells must be clear.
            if next_cell != target && map.terrain(next_cell) != Some(Terrain::Clear) {
                continue;
            }

            let next_round = current_round + 1;
            let next_state = (next_cell.q, next_cell.r, next_round);

            // Each state only needs to be explored once.
            if !discovered.insert(next_state) {
                continue;
            }

            came_from.insert(next_state, (current_state, direction));

            let next_cost = cost + 1;
            let heuristic = next_cell.distance(target);

            open_set.push(Reverse((next_cost + heuristic, next_cost, next_cell.q, next_cell.r)));
        }
    }

    None
}

/*/
fn generate_test_map(radius: u32) -> DefaultMap {
    let center = Cell { q: 0, r: 0 };

    let island_centers = [
        Cell { q: 0, r: -3 },
        Cell { q: 3, r: -3 },
        Cell { q: 3, r: 0 },
        Cell { q: 0, r: 3 },
        Cell { q: -3, r: 3 },
        Cell { q: -3, r: 0 },
        Cell { q: -2, r: -2 },
        Cell { q: 2, r: 2 },
    ];

    let cells = center
        .disc(radius)
        .map(|cell| {
            let island = island_centers
                .iter()
                .position(|&island_center| cell.distance(island_center) <= 1);

            let terrain = if let Some(id) = island {
                Terrain::Island(IslandId(id as u8))
            } else {
                match (cell.q + cell.r).rem_euclid(5) {
                    0 => Terrain::Rock,
                    1 => Terrain::Cliff,
                    _ => Terrain::Clear,
                }
            };

            (cell, terrain)
        })
        .collect::<Vec<_>>();

    let cells = center
        .disc(radius)
        .map(|cell| {
            let island = island_centers
                .iter()
                .position(|&island_center| cell.distance(island_center) <= 1);

            let terrain = match island {
                Some(id) => Terrain::Island(IslandId(id as u8)),
                None => Terrain::Clear,
            };

            (cell, terrain)
        })
        .collect::<Vec<_>>();

    DefaultMap::try_new(radius, cells).unwrap()
}
*/

fn generate_test_map(radius: u32) -> DefaultMap {
    let center = Cell { q: 0, r: 0 };

    let island_centers = [
        Cell { q: 0, r: -8 },
        Cell { q: 4, r: -4 },
        Cell { q: 8, r: 0 },
        Cell { q: 4, r: 4 },
        Cell { q: 0, r: 8 },
        Cell { q: -4, r: 4 },
        Cell { q: -8, r: 0 },
        Cell { q: -4, r: -4 },
    ];

    let cells = center
        .disc(radius)
        .map(|cell| {
            let island = island_centers
                .iter()
                .position(|&island_center| cell.distance(island_center) <= 1);

            let terrain = if let Some(id) = island {
                Terrain::Island(IslandId(id as u8))
            } else if island_centers
                .iter()
                .any(|&island_center| cell.distance(island_center) <= 2)
            {
                Terrain::Clear
            } else {
                match (cell.q * 7 + cell.r * 11).rem_euclid(5) {
                    0 => Terrain::Rock,
                    1 => Terrain::Cliff,
                    _ => Terrain::Clear,
                }
            };

            (cell, terrain)
        })
        .collect::<Vec<_>>();

    DefaultMap::try_new(radius, cells).unwrap()
}

fn find_islands(map: &impl Map) -> HashMap<IslandId, Vec<Cell>> {
    let mut islands: HashMap<IslandId, Vec<Cell>> = HashMap::new();

    let center: Cell = Cell { q: 0, r: 0 };

    for cell in center.disc(map.radius()) {
        if let Some(Terrain::Island(id)) = map.terrain(cell) {
            islands.entry(id).or_default().push(cell);
        }
    }

    islands
}

#[cfg(test)]

mod tests {
    use super::*;

    #[test]
    fn test_find_path() {
        let map = generate_test_map(12);
        let islands = find_islands(&map);

        let start = Cell { q: 0, r: 0 }
            .disc(map.radius())
            .find(|&cell| map.terrain(cell) == Some(Terrain::Clear))
            .unwrap();

        println!("Start: {:?} ({:?})", start, map.terrain(start));

        for (id, cells) in &islands {
            let target = cells[0];

            let path = find_path(&map, start, target, 42, 0);

            match path {
                Some(path) => {
                    println!(
                        "Island {}, target {{ q:{}, r:{} }}: path length {}",
                        id.0,
                        target.q,
                        target.r,
                        path.len()
                    );
                }
                None => {
                    println!(
                        "Island {}, target {{ q:{}, r:{} }}: no path found",
                        id.0, target.q, target.r
                    );
                }
            }
        }

        assert_eq!(islands.len(), 8);
    }
}
