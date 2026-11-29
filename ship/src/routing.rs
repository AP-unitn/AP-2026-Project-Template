//! Ship's routing algorithm.

use geometry::{Cell, Direction, Map, Terrain};
use shared::{IslandId, Round, Seed};
use std::collections::hash_map::Entry;
use std::collections::{HashMap, VecDeque};
use wind::wind_at;

const DIRECTIONS: [Direction; 6] = [
    Direction::East,
    Direction::NorthEast,
    Direction::NorthWest,
    Direction::West,
    Direction::SouthWest,
    Direction::SouthEast,
];

#[derive(Debug, PartialEq, Eq)]
enum RouteStep {
    Move(Cell),
    Hold,
}

#[cfg_attr(not(test), expect(dead_code, reason = "Routing is not yet called"))]
fn shortest_path(
    map: &impl Map,
    start: Cell,
    target: IslandId,
    start_round: Round,
    last_round: Round,
    weather_seed: Seed,
) -> Option<Vec<RouteStep>> {
    if !map.is_water(start) {
        return None;
    }

    let start_state = (start, start_round);
    let mut predecessors = HashMap::from([(start_state, start_state)]);
    let mut queue = VecDeque::from([start_state]);

    while let Some((cell, round)) = queue.pop_front() {
        if cell
            .neighbours()
            .iter()
            .any(|&neighbour| map.terrain(neighbour) == Some(Terrain::Island(target)))
        {
            let mut route = Vec::new();
            let mut current_state = (cell, round);

            while current_state != start_state {
                let previous_state = *predecessors.get(&current_state)?;

                let step = if previous_state.0 == current_state.0 {
                    RouteStep::Hold
                } else {
                    RouteStep::Move(current_state.0)
                };

                route.push(step);
                current_state = previous_state;
            }

            route.reverse();
            return Some(route);
        }

        if round > last_round {
            continue;
        }

        let wind = wind_at(weather_seed, round);

        let Some(next_round) = round.checked_add(1) else {
            continue;
        };

        for direction in DIRECTIONS {
            if direction.relative_angle(wind) == 3 {
                continue;
            }

            let neighbour = cell.neighbour(direction);

            if map.terrain(neighbour) == Some(Terrain::Clear) && !predecessors.contains_key(&(neighbour, next_round)) {
                predecessors.insert((neighbour, next_round), (cell, round));
                queue.push_back((neighbour, next_round));
            }
        }

        let wait_state = (cell, next_round);

        if let Entry::Vacant(entry) = predecessors.entry(wait_state) {
            entry.insert((cell, round));
            queue.push_back(wait_state);
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use geometry::DefaultMap;

    const MAP_RADIUS: u32 = 16;
    const ISLANDS: [(Cell, Terrain); 3] = [
        (Cell { q: -1, r: 1 }, Terrain::Island(IslandId(1))),
        (Cell { q: 1, r: 2 }, Terrain::Island(IslandId(2))),
        (Cell { q: -3, r: 4 }, Terrain::Island(IslandId(3))),
    ];
    const START_ROUND: Round = 1;
    const LAST_ROUND: Round = 69;
    const SEED: Seed = 1001;

    /// Map of radius [`MAP_RADIUS`]: clear water everywhere
    /// except the single-cell islands in [`ISLANDS`]
    fn test_map() -> DefaultMap {
        let origin = Cell { q: 0, r: 0 };

        DefaultMap::try_new(
            MAP_RADIUS,
            origin.disc(MAP_RADIUS).map(|cell| {
                let terrain = ISLANDS
                    .iter()
                    .find(|(island, _)| *island == cell)
                    .map_or(Terrain::Clear, |(_, terrain)| *terrain);
                (cell, terrain)
            }),
        )
        .expect("test map should be valid")
    }

    #[test]
    fn starting_adjacent_to_island() {
        let map = test_map();
        // start cell (0, 0) is adjacent to ISLANDS[0].0,
        // with coordinates (-1, 1) (its south-west neighbour)
        let start = Cell { q: 0, r: 0 };

        assert_eq!(
            shortest_path(&map, start, IslandId(1), START_ROUND, LAST_ROUND, SEED),
            Some(vec![])
        );
    }

    #[test]
    fn starting_from_land() {
        let map = test_map();
        // start on the island cell itself
        let start = ISLANDS[0].0;

        assert_eq!(
            shortest_path(&map, start, IslandId(1), START_ROUND, LAST_ROUND, SEED),
            None
        );
    }

    #[test]
    fn starting_from_out_of_bounds() {
        let map = test_map();
        let start = Cell { q: 1001, r: 1001 };

        assert_eq!(
            shortest_path(&map, start, IslandId(1), START_ROUND, LAST_ROUND, SEED),
            None
        );
    }
}
