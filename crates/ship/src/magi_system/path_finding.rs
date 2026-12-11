use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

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
    pub next_wind_direction: Direction,
}

// Returns the direction opposite to the given one.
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

//Generates a map containing eight test islands.
pub fn generate_test_map(radius: u32) -> DefaultMap {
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

//Groups map cells by their island ID.
fn find_islands(map: &impl Map) -> HashMap<IslandId, Vec<Cell>> {
    let mut islands: HashMap<IslandId, Vec<Cell>> = HashMap::new();

    let center = Cell { q: 0, r: 0 };

    for cell in center.disc(map.radius()) {
        if let Some(Terrain::Island(id)) = map.terrain(cell) {
            islands.entry(id).or_default().push(cell);
        }
    }

    islands
}

//Finds a path from the starting cell to each island using A*.
pub fn test_find_path(map: &DefaultMap) -> Vec<Vec<MovementStep>> {
    let islands = find_islands(map);

    let start = Cell { q: 0, r: 0 }
        .disc(map.radius())
        .find(|&cell| map.terrain(cell) == Some(Terrain::Clear))
        .unwrap();

    println!("Start: {:?} ({:?})", start, map.terrain(start));

    let mut paths = Vec::new();

    for (id, cells) in &islands {
        let target = cells[0];

        match find_path_astar(map, start, target, 42, 0) {
            Some(path) => {
                assert!(validate_path(map, &path, target, 42, 0), "AStar invalid");

                assert!(validate_path_order(&path), "AStar path is not ordered correctly");

                paths.push(path);
            }

            None => {
                println!("Island {}: no path found", id.0);
            }
        }
    }

    paths
}

/// Finds the shortest valid path using A*.
pub fn find_path_astar(
    map: &impl Map,
    start: Cell,
    target: Cell,
    seed: u64,
    start_round: u32,
) -> Option<Vec<MovementStep>> {
    if map.terrain(start) != Some(Terrain::Clear) || map.terrain(target).is_none() {
        return None;
    }

    if start == target {
        return Some(Vec::new());
    }

    if start_round >= MAX_ROUNDS {
        return None;
    }

    // State includes the round because wind changes over time.
    type State = (i32, i32, u32);

    let start_state: State = (start.q, start.r, start_round);

    // Priority: estimated total cost, current cost, coordinates.
    let mut open_set = BinaryHeap::new();

    open_set.push(Reverse((start.distance(target), 0, start.q, start.r)));

    let mut came_from: HashMap<State, (State, Direction)> = HashMap::new();

    let mut discovered = HashSet::new();
    discovered.insert(start_state);

    while let Some(Reverse((_, cost, q, r))) = open_set.pop() {
        let current_cell = Cell { q, r };
        let current_round = start_round + cost;

        let current_state = (q, r, current_round);

        // Reconstruct the path once the target is reached.
        if current_cell == target {
            let mut path = Vec::new();
            let mut state = current_state;

            while state != start_state {
                let (previous_state, direction) = came_from[&state];

                let previous_cell = Cell {
                    q: previous_state.0,
                    r: previous_state.1,
                };

                let next_cell = Cell { q: state.0, r: state.1 };

                let wind_direction = wind_at(seed, previous_state.2);

                path.push(MovementStep {
                    current_cell: previous_cell,
                    next_cell,
                    movement_direction: direction,
                    next_wind_direction: wind_direction,
                });

                state = previous_state;
            }

            path.reverse();
            return Some(path);
        }

        if current_round >= MAX_ROUNDS {
            continue;
        }

        let wind_direction = wind_at(seed, current_round);
        let forbidden_direction = opposite(wind_direction);

        for direction in DIRECTIONS {
            if direction == forbidden_direction {
                continue;
            }

            let next_cell = current_cell.neighbour(direction);
            let terrain = map.terrain(next_cell);

            // Only clear cells and the target can be entered.
            let is_traversable = next_cell == target || terrain == Some(Terrain::Clear);

            if !is_traversable {
                continue;
            }

            let next_round = current_round + 1;
            let next_state = (next_cell.q, next_cell.r, next_round);

            if !discovered.insert(next_state) {
                continue;
            }

            came_from.insert(next_state, (current_state, direction));

            let next_cost = cost + 1;

            // Hexagonal distance provides the A* heuristic.
            let heuristic = next_cell.distance(target);

            open_set.push(Reverse((next_cost + heuristic, next_cost, next_cell.q, next_cell.r)));
        }
    }

    None
}

/// Checks whether every movement follows the terrain and wind rules.
pub fn validate_path(map: &impl Map, path: &[MovementStep], target: Cell, seed: u64, start_round: u32) -> bool {
    for (i, step) in path.iter().enumerate() {
        let round = start_round + i as u32;
        let wind = wind_at(seed, round);

        let expected_cell = step.current_cell.neighbour(step.movement_direction);

        let valid = expected_cell == step.next_cell
            && step.movement_direction != opposite(wind)
            && (step.next_cell == target || map.terrain(step.next_cell) == Some(Terrain::Clear));

        if !valid {
            println!(
                "INVALID STEP at round {}: {:?} -> {:?}, direction {:?}, wind {:?}",
                round, step.current_cell, step.next_cell, step.movement_direction, wind
            );

            return false;
        }
    }

    if let Some(last_step) = path.last() {
        if last_step.next_cell != target {
            return false;
        }
    }

    true
}

/// Checks that consecutive movements are connected.
pub fn validate_path_order(path: &[MovementStep]) -> bool {
    if path.is_empty() {
        return false;
    }

    for pair in path.windows(2) {
        if pair[0].next_cell != pair[1].current_cell {
            println!("Broken path: {:?} != {:?}", pair[0].next_cell, pair[1].current_cell);

            return false;
        }
    }

    true
}
