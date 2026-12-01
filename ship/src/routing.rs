//! Ship's routing algorithm.

use geometry::{Cell, Direction, Map, Terrain};
use shared::{IslandId, Round, Seed};
use std::collections::hash_map::Entry;
use std::collections::{HashMap, VecDeque};
use wind::wind_at;

/// Fixed order: it decides which of several equally short
/// routes is returned, keeping the result deterministic.
const DIRECTIONS: [Direction; 6] = [
    Direction::East,
    Direction::NorthEast,
    Direction::NorthWest,
    Direction::West,
    Direction::SouthWest,
    Direction::SouthEast,
];

/// One action of a route, taking one round.
#[derive(Debug, PartialEq, Eq)]
enum RouteStep {
    /// Move to this cell, a neighbour of the current one.
    Move(Cell),
    /// Stay in the current cell.
    Hold,
}

/// Result of a search by [`shortest_path`].
#[derive(Debug, PartialEq, Eq)]
enum SearchOutcome {
    /// A shortest route to a goal, one step per round, starting from the
    /// round after the start state. Empty if the start is already a goal.
    Found(Vec<RouteStep>),
    /// The expansion budget ran out before a goal was found. A route may
    /// still exist.
    BudgetExhausted,
    /// No goal can be reached within the horizon. The search explored every,
    /// reachable state, or the start cell is not a water cell.
    NoRoute,
}

/// Finds a route from `start` to a cell where `is_goal` holds, taking the
/// fewest rounds.
///
/// The first action is taken in `start_round` and the last one in
/// `last_round`, so the route has at most `last_round - start_round + 1`
/// steps. The wind of each round comes from `weather_seed`, and a move
/// on the course shut by the wind is never taken. Only clear water is
/// entered, so rocks are avoided, but `start` may itself be a rock.
/// `is_goal` is only called on water cells.
///
/// `budget` is the largest number of states the search may expand:
/// it bounds the work, not the result. Among equally short routes the
/// same one is always returned.
///
/// Returns [`SearchOutcome::Found`] with the route, [`SearchOutcome::BudgetExhausted`]
/// if the budget runs out first, or [`SearchOutcome::NoRoute`] if no goal can
/// be reached within `last_round` or `start` is not a water cell.
#[cfg_attr(not(test), expect(dead_code, reason = "Routing is not yet called"))]
fn shortest_path(
    map: &impl Map,
    start: Cell,
    is_goal: impl Fn(Cell) -> bool,
    start_round: Round,
    last_round: Round,
    weather_seed: Seed,
    budget: usize,
) -> SearchOutcome {
    if !map.is_water(start) {
        return SearchOutcome::NoRoute;
    }

    // `wind_at` regenerates a whole block of directions on every call,
    // so the wind of each round is computed once, before the search.
    let winds: Vec<Direction> = (start_round..=last_round)
        .map(|round| wind_at(weather_seed, round))
        .collect();

    let start_state = (start, start_round);
    // `start_state` is its own predecessor. This is used to mark
    // it as visited and to stop the path reconstruction.
    let mut predecessors = HashMap::from([(start_state, start_state)]);
    let mut queue = VecDeque::from([start_state]);

    let mut remaining_budget = budget;

    while let Some((cell, round)) = queue.pop_front() {
        // Checked when a state is popped out of the queue, so that a route
        // starting on a goal is empty. `is_goal` is only called on water
        // cells: the start is checked above, and only clear cells are entered.
        if is_goal(cell) {
            return rebuild_route(&predecessors, start_state, (cell, round))
                .map_or(SearchOutcome::NoRoute, SearchOutcome::Found);
        }

        // A state after the last playable round can still be a goal,
        // as it is reached with the last move, but it is not expanded:
        // no action is left. This also bounds the search, since holding
        // would otherwise add a new state every round. Arriving this late
        // is of little use anyway, as mooring takes one more round.
        if round > last_round {
            continue;
        }

        let Some(left) = remaining_budget.checked_sub(1) else {
            return SearchOutcome::BudgetExhausted;
        };
        remaining_budget = left;

        let Some(&wind) = winds.get((round - start_round) as usize) else {
            continue;
        };

        let Some(next_round) = round.checked_add(1) else {
            continue;
        };

        for direction in DIRECTIONS {
            // Wind convention: the returned direction is the one the wind
            // blows towards, and the shut course is the opposite one
            // (`relative_angle == 3`).
            if direction.relative_angle(wind) == 3 {
                continue;
            }

            let neighbour = cell.neighbour(direction);

            // Only `Terrain::Clear`, as moving onto a rock
            // costs half of the hull strength, rounded up.
            if map.terrain(neighbour) == Some(Terrain::Clear) && !predecessors.contains_key(&(neighbour, next_round)) {
                predecessors.insert((neighbour, next_round), (cell, round));
                queue.push_back((neighbour, next_round));
            }
        }

        // Staying in place is allowed and leads to the state `(cell, next_round)`.
        let wait_state = (cell, next_round);

        if let Entry::Vacant(entry) = predecessors.entry(wait_state) {
            entry.insert((cell, round));
            queue.push_back(wait_state);
        }
    }

    SearchOutcome::NoRoute
}

/// Rebuilds the route that reaches `goal_state` by following `predecessors`
/// backwards until `start_state`.
///
/// The route excludes the start and ends with the step into `goal_state`:
/// a move when the cell changes, a hold when it stays the same. It is empty
/// when `goal_state` is `start_state`.
///
/// Returns `None` if some state on the way has no predecessor. This cannot
/// happen with the map built by [`shortest_path`], where every state is inserted
/// together with its predecessor.
fn rebuild_route(
    predecessors: &HashMap<(Cell, Round), (Cell, Round)>,
    start_state: (Cell, Round),
    goal_state: (Cell, Round),
) -> Option<Vec<RouteStep>> {
    let mut route = Vec::new();
    let mut current_state = goal_state;

    while current_state != start_state {
        // The `?` should never trigger, as every state
        // was inserted together with its predecessor.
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
    Some(route)
}

/// Goal predicate for [`shortest_path`]: returns true for
/// the cells neighbouring a cell of the island `target`.
#[cfg_attr(not(test), expect(dead_code, reason = "Routing is not yet called"))]
fn next_to_island(map: &impl Map, target: IslandId) -> impl Fn(Cell) -> bool {
    move |cell| {
        cell.neighbours()
            .iter()
            .any(|neighbour| map.terrain(*neighbour) == Some(Terrain::Island(target)))
    }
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
    const BUDGET: usize = usize::MAX;

    /// Map of radius [`MAP_RADIUS`]: clear water everywhere except the
    /// cells listed in `special`, which take the given terrain.
    fn test_map(special: &[(Cell, Terrain)]) -> DefaultMap {
        let origin = Cell { q: 0, r: 0 };

        DefaultMap::try_new(
            MAP_RADIUS,
            origin.disc(MAP_RADIUS).map(|cell| {
                let terrain = special
                    .iter()
                    .find(|(special_cell, _)| *special_cell == cell)
                    .map_or(Terrain::Clear, |(_, terrain)| *terrain);
                (cell, terrain)
            }),
        )
        .expect("test map should be valid")
    }

    /// Map with island 1 two cells upwind of the origin in [`START_ROUND`].
    /// Returns the map, the start cell (the origin) and the target island.
    fn upwind_setup() -> (DefaultMap, Cell, IslandId) {
        let wind = wind_at(SEED, START_ROUND);

        let upwind = DIRECTIONS
            .iter()
            .find(|direction| direction.relative_angle(wind) == 3)
            .expect("a direction against the wind should always exist");

        let start = Cell { q: 0, r: 0 };
        // Island two cells upwind: the direct course is shut in the first round.
        let island = start.neighbour(*upwind).neighbour(*upwind);
        let target = IslandId(1);
        let special = [(island, Terrain::Island(target))];

        let map = test_map(&special);

        (map, start, target)
    }

    /// Map with island 3 surrounded by rocks, so it cannot be reached
    /// while the rocks are avoided.
    /// Returns the map, the start cell (the origin) and the target island.
    fn surrounded_island_setup() -> (DefaultMap, Cell, IslandId) {
        let mut special = ISLANDS.to_vec();
        // `ISLANDS[2]` is island 3.
        special.extend(ISLANDS[2].0.neighbours().map(|neighbour| (neighbour, Terrain::Rock)));

        let map = test_map(&special);

        let target = IslandId(3);
        let start = Cell { q: 0, r: 0 };

        (map, start, target)
    }

    /// Helper function to assert that a route
    /// yielded by [`shortest_path`] is valid.
    #[track_caller]
    fn assert_valid_route(
        map: &impl Map,
        start: Cell,
        target: IslandId,
        start_round: Round,
        last_round: Round,
        weather_seed: Seed,
        route: &[RouteStep],
    ) {
        let mut curr_cell = start;
        let mut curr_round = start_round;

        for step in route {
            let wind = wind_at(weather_seed, curr_round);

            match step {
                RouteStep::Move(next) => {
                    // Find the direction `dir` such that `curr_cell.neighbour(dir) == *next`.
                    // If there is none, `next` is not a neighbour and the function panics.
                    let direction = DIRECTIONS
                        .iter()
                        .find(|&dir| curr_cell.neighbour(*dir) == *next)
                        .unwrap_or_else(|| panic!("{next:?} is not a neighbour of {curr_cell:?}"));

                    assert_eq!(
                        map.terrain(*next),
                        Some(Terrain::Clear),
                        "cell {next:?} is not clear water"
                    );

                    assert_ne!(
                        wind.relative_angle(*direction),
                        3,
                        "move against the wind at round {curr_round}"
                    );

                    curr_cell = *next;
                }

                RouteStep::Hold => {
                    // The cell doesn't change.
                }
            }

            curr_round += 1;
        }

        assert!(
            curr_cell
                .neighbours()
                .iter()
                .any(|cell| map.terrain(*cell) == Some(Terrain::Island(target))),
            "last cell is not neighbouring the goal"
        );

        assert!(curr_round <= last_round + 1, "route ends after last_round + 1");
    }

    #[test]
    fn starting_adjacent_to_island() {
        let map = test_map(&ISLANDS);
        // The start cell (0, 0) is adjacent to `ISLANDS[0].0`,
        // with coordinates (-1, 1) (its south-west neighbour).
        let start = Cell { q: 0, r: 0 };

        let target = IslandId(1);

        assert_eq!(
            shortest_path(
                &map,
                start,
                next_to_island(&map, target),
                START_ROUND,
                LAST_ROUND,
                SEED,
                BUDGET
            ),
            SearchOutcome::Found(vec![])
        );
    }

    #[test]
    fn starting_from_land() {
        let map = test_map(&ISLANDS);
        // Start on the island cell itself.
        let start = ISLANDS[0].0;

        let target = IslandId(1);

        assert_eq!(
            shortest_path(
                &map,
                start,
                next_to_island(&map, target),
                START_ROUND,
                LAST_ROUND,
                SEED,
                BUDGET
            ),
            SearchOutcome::NoRoute
        );
    }

    #[test]
    fn starting_from_out_of_bounds() {
        let map = test_map(&ISLANDS);
        let start = Cell { q: 1001, r: 1001 };

        let target = IslandId(1);

        assert_eq!(
            shortest_path(
                &map,
                start,
                next_to_island(&map, target),
                START_ROUND,
                LAST_ROUND,
                SEED,
                BUDGET
            ),
            SearchOutcome::NoRoute
        );
    }

    #[test]
    fn route_to_distant_island_is_valid() {
        let map = test_map(&ISLANDS);
        let start = Cell { q: 0, r: 0 };
        let target = IslandId(3);

        let SearchOutcome::Found(route) = shortest_path(
            &map,
            start,
            next_to_island(&map, target),
            START_ROUND,
            LAST_ROUND,
            SEED,
            BUDGET,
        ) else {
            panic!("a route to island 3 should exist");
        };

        // It is only checked whether the route is valid and not the length of it
        // as with a pseudo-random wind the exact route length is not known beforehand.
        assert_valid_route(&map, start, target, START_ROUND, LAST_ROUND, SEED, &route);
    }

    #[test]
    fn route_upwind_takes_two_steps() {
        let (map, start, target) = upwind_setup();

        let SearchOutcome::Found(route) = shortest_path(
            &map,
            start,
            next_to_island(&map, target),
            START_ROUND,
            LAST_ROUND,
            SEED,
            BUDGET,
        ) else {
            panic!("a route to island 1 should exist");
        };

        assert_valid_route(&map, start, target, START_ROUND, LAST_ROUND, SEED, &route);

        // The only mooring cell one step away is `start + upwind`, and that move is
        // shut in the first round, so one step is not enough. The wind turns at most
        // one step per round, so in the second round at least one of these stays
        // open: hold then move upwind, or the two side moves (`upwind - 1`, `upwind + 1`)
        // in either order. So it takes exactly two steps.
        assert_eq!(route.len(), 2);
    }

    #[test]
    fn route_with_wind_takes_one_step() {
        let wind = wind_at(SEED, START_ROUND);

        let start = Cell { q: 0, r: 0 };

        let island = start.neighbour(wind).neighbour(wind);
        let target = IslandId(1);
        let special = [(island, Terrain::Island(target))];

        let map = test_map(&special);

        let SearchOutcome::Found(route) = shortest_path(
            &map,
            start,
            next_to_island(&map, target),
            START_ROUND,
            LAST_ROUND,
            SEED,
            BUDGET,
        ) else {
            panic!("a route to island 1 should exist");
        };

        assert_valid_route(&map, start, target, START_ROUND, LAST_ROUND, SEED, &route);

        assert_eq!(
            route,
            vec![RouteStep::Move(start.neighbour(wind))],
            "with the wind, a single direct move should reach the island"
        );
    }

    #[test]
    fn route_upwind_with_one_action_is_none() {
        let (map, start, target) = upwind_setup();

        assert_eq!(
            shortest_path(
                &map,
                start,
                next_to_island(&map, target),
                START_ROUND,
                START_ROUND,
                SEED,
                BUDGET
            ),
            SearchOutcome::NoRoute,
            "with a single action, an island two cells upwind cannot be reached"
        );
    }

    #[test]
    fn route_upwind_with_just_enough_actions_takes_two_steps() {
        let (map, start, target) = upwind_setup();

        let SearchOutcome::Found(route) = shortest_path(
            &map,
            start,
            next_to_island(&map, target),
            START_ROUND,
            START_ROUND + 1,
            SEED,
            BUDGET,
        ) else {
            panic!("a route to island 1 should exist");
        };

        assert_valid_route(&map, start, target, START_ROUND, START_ROUND + 1, SEED, &route);

        assert_eq!(
            route.len(),
            2,
            "there should be just enough rounds to make it to the island"
        );
    }

    #[test]
    fn starting_from_rock_can_leave() {
        let rock = (Cell { q: 0, r: 0 }, Terrain::Rock);
        let mut special = ISLANDS.to_vec();
        special.push(rock);

        let target = IslandId(3);

        let map = test_map(&special);

        let SearchOutcome::Found(route) = shortest_path(
            &map,
            rock.0,
            next_to_island(&map, target),
            START_ROUND,
            LAST_ROUND,
            SEED,
            BUDGET,
        ) else {
            panic!("a route to island 3 should exist");
        };

        assert_valid_route(&map, rock.0, target, START_ROUND, LAST_ROUND, SEED, &route);

        assert!(
            !route.is_empty(),
            "the rock is not next to island 3, so the ship has to move off it"
        );
    }

    #[test]
    fn island_surrounded_by_rocks_is_unreachable() {
        let (map, start, target) = surrounded_island_setup();

        let route = shortest_path(
            &map,
            start,
            next_to_island(&map, target),
            START_ROUND,
            LAST_ROUND,
            SEED,
            BUDGET,
        );

        // `None` is the expected value for now, because the current implementation
        // of `shortest_path()` doesn't let the ship navigate on rocks.
        assert_eq!(
            route,
            SearchOutcome::NoRoute,
            "island surrounded by rocks should be unreachable"
        );
    }

    #[test]
    fn route_to_cell_with_wind_takes_one_step() {
        let map = test_map(&[]);

        let wind = wind_at(SEED, START_ROUND);

        let start = Cell { q: 0, r: 0 };
        let goal_cell = start.neighbour(wind);

        let SearchOutcome::Found(route) = shortest_path(
            &map,
            start,
            |cell| cell == goal_cell,
            START_ROUND,
            LAST_ROUND,
            SEED,
            BUDGET,
        ) else {
            panic!("a route to the goal cell should exist");
        };

        assert_eq!(
            route,
            vec![RouteStep::Move(goal_cell)],
            "with the wind, a cell next to the start is one move away"
        );
    }

    #[test]
    fn starting_adjacent_to_island_with_no_budget() {
        let map = test_map(&ISLANDS);
        let start = Cell { q: 0, r: 0 };
        let target = IslandId(1);

        let outcome = shortest_path(
            &map,
            start,
            next_to_island(&map, target),
            START_ROUND,
            LAST_ROUND,
            SEED,
            0,
        );

        assert_eq!(
            outcome,
            SearchOutcome::Found(vec![]),
            "a start that is already a goal needs no expansion"
        );
    }

    #[test]
    fn route_upwind_with_budget_one_is_exhausted() {
        let (map, start, target) = upwind_setup();

        let outcome = shortest_path(
            &map,
            start,
            next_to_island(&map, target),
            START_ROUND,
            LAST_ROUND,
            SEED,
            1,
        );

        // The island is two cells upwind, so the route takes exactly two steps
        // (see `route_upwind_takes_two_steps`). Reaching a state two rounds ahead
        // needs expanding the start and one state of the next round: at least
        // two expansions, whatever the wind.
        assert_eq!(
            outcome,
            SearchOutcome::BudgetExhausted,
            "two steps need at least two expansions"
        );
    }

    #[test]
    fn small_budget_on_unreachable_island_is_exhausted() {
        let (map, start, target) = surrounded_island_setup();

        let outcome = shortest_path(
            &map,
            start,
            next_to_island(&map, target),
            START_ROUND,
            LAST_ROUND,
            SEED,
            10,
        );

        // Telling that no route exists means expanding every reachable state
        // up to `LAST_ROUND`, far more than 10.
        assert_eq!(
            outcome,
            SearchOutcome::BudgetExhausted,
            "a small budget runs out before the search can tell that no route exists"
        );
    }
}
