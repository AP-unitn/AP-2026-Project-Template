//! Routing of the Ship: plans the shortest route towards a goal, taking
//! wind, holds, rocks and the last playable round into account.
//!
//! [`plan_route`] is the entry point; [`shortest_path`] is the search behind it.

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

/// Where a route should lead: each goal decides which cells end the route.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(not(test), expect(dead_code, reason = ""))]
pub(crate) enum NavGoal {
    /// Reach a water cell next to the island, where the ship can moor.
    /// Mooring is a separate action and is not part of the route.
    ReachIsland(IslandId),
    /// Reach this exact cell.
    ReachCell(Cell),
    /// Reach a cell at most `within` cells away from `target`.
    Approach { target: Cell, within: u32 },
    /// Reach a cell at least `at_least` cells away from `from`.
    Flee { from: Cell, at_least: u32 },
}

impl NavGoal {
    /// Returns whether a route towards this goal can end in `cell`.
    /// `map` is only read for [`NavGoal::ReachIsland`].
    fn is_reached(self, map: &impl Map, cell: Cell) -> bool {
        match self {
            Self::ReachIsland(target) => cell
                .neighbours()
                .iter()
                .any(|neighbour| map.terrain(*neighbour) == Some(Terrain::Island(target))),

            Self::ReachCell(target) => cell == target,

            Self::Approach { target, within } => cell.distance(target) <= within,

            Self::Flee { from, at_least } => cell.distance(from) >= at_least,
        }
    }
}

/// How the search for a [`NavigationPlan`] ended.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum RouteStatus {
    /// The plan reaches the goal.
    ReachedGoal,
    /// The budget ran out before a goal was found. A route may still
    /// exist, so a search with a larget budget may find it.
    BudgetExhausted,
    /// No goal can be reached by the last playable round, or the start
    /// is not a water cell.
    NoRouteWithinHorizon,
}

/// The result of [`plan_route`]: the route, if any, and how the search ended.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "The coordinator does not call the routing yet")
)]
pub(crate) struct NavigationPlan {
    /// One step per round, starting from the start round. Empty when
    /// no route was found, or when the start already reaches the goal.
    pub(crate) steps: Vec<RouteStep>,
    /// The rounds needed to reach the goal, that is the number of steps,
    /// not counting the round spent mooring. `None` when no route was found.
    pub(crate) eta: Option<u32>,
    /// How the search ended.
    pub(crate) status: RouteStatus,
    /// Whether the route enters a rock, which costs half of the initial hull.
    /// Never true unless [`SearchParams::allow_rock_hit`] was set.
    pub(crate) hits_rock: bool,
}

/// How a route search is run: when it starts and ends, under which wind,
/// whether it may enter a rock, and how much work it may do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SearchParams {
    /// The round in which the first action is taken.
    pub(crate) start_round: Round,
    /// The last round in which an action can be taken.
    pub(crate) last_round: Round,
    /// The seed the wind of every round is computed from.
    pub(crate) weather_seed: Seed,
    /// Whether the route may enter one rock (see [`shortest_path`]).
    pub(crate) allow_rock_hit: bool,
    /// The largest number of states the search may expand.
    pub(crate) budget: usize,
}

/// Plans a route from `start` towards `goal`, taking the fewest rounds.
///
/// This is the entry point of the routing: it turns `goal` into the
/// condition used by [`shortest_path`], and the outcome of the search
/// into a [`NavigationPlan`]. `params` is passed on unchanged: see
/// [`SearchParams`] and [`shortest_path`] for rounds, wind, rocks and `budget`.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "The coordinator does not call the routing yet")
)]
pub(crate) fn plan_route(map: &impl Map, start: Cell, goal: NavGoal, params: SearchParams) -> NavigationPlan {
    let outcome = shortest_path(map, start, |cell| goal.is_reached(map, cell), params);

    match outcome {
        SearchOutcome::Found { route, hit_rock } => {
            let eta = u32::try_from(route.len()).ok();

            NavigationPlan {
                steps: route,
                eta,
                status: RouteStatus::ReachedGoal,
                hits_rock: hit_rock,
            }
        }

        SearchOutcome::BudgetExhausted => NavigationPlan {
            steps: vec![],
            eta: None,
            status: RouteStatus::BudgetExhausted,
            hits_rock: false,
        },

        SearchOutcome::NoRoute => NavigationPlan {
            steps: vec![],
            eta: None,
            status: RouteStatus::NoRouteWithinHorizon,
            hits_rock: false,
        },
    }
}

/// One action of a route, taking one round.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum RouteStep {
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
    /// `hit_rock` tells whether the route enters a rock.
    Found { route: Vec<RouteStep>, hit_rock: bool },
    /// The expansion budget ran out before a goal was found. A route may
    /// still exist.
    BudgetExhausted,
    /// No goal can be reached within the horizon. The search explored every
    /// reachable state, or the start cell is not a water cell.
    NoRoute,
}

/// A state of the search: where the ship is, when, and whether the route
/// has already entered a rock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct RouteState {
    cell: Cell,
    /// The round in which the next action is taken: a move taken
    /// in round `r` leads to a state with round `r + 1`.
    round: Round,
    hit_rock: bool,
}

/// Finds a route from `start` to a cell where `is_goal` holds, taking the
/// fewest rounds.
///
/// The first action is taken in `start_round` and the last one in
/// `last_round`, so the route has at most `last_round - start_round + 1`
/// steps. The wind of each round comes from `weather_seed`, and a move
/// on the course shut by the wind is never taken. `is_goal` is only called
/// on water cells.
///
/// `allow_rock_hit` lets the route enter one rock. A rock takes half of the
/// initial hull, rounded up, so a second one would always sink the ship:
/// a route never enters more than one. Pass `true` only if the ship survives
/// one hit. Starting on a rock or staying on it costs nothing, so `start`
/// may itself be a rock.
///
/// `budget` is the largest number of states the search may expand:
/// it bounds the work, not the result. Among equally short routes the
/// same one is always returned.
///
/// Returns [`SearchOutcome::Found`] with the route, [`SearchOutcome::BudgetExhausted`]
/// if the budget runs out first, or [`SearchOutcome::NoRoute`] if no goal can
/// be reached within `last_round` or `start` is not a water cell.
fn shortest_path(map: &impl Map, start: Cell, is_goal: impl Fn(Cell) -> bool, params: SearchParams) -> SearchOutcome {
    if !map.is_water(start) {
        return SearchOutcome::NoRoute;
    }

    let SearchParams {
        start_round,
        last_round,
        weather_seed,
        allow_rock_hit,
        budget,
    } = params;

    // `wind_at` regenerates a whole block of directions on every call,
    // so the wind of each round is computed once, before the search.
    let winds: Vec<Direction> = (start_round..=last_round)
        .map(|round| wind_at(weather_seed, round))
        .collect();

    let start_state = RouteState {
        cell: start,
        round: start_round,
        hit_rock: false,
    };
    // `start_state` is its own predecessor. This is used to mark
    // it as visited and to stop the path reconstruction.
    let mut predecessors = HashMap::from([(start_state, start_state)]);
    let mut queue = VecDeque::from([start_state]);

    let mut remaining_budget = budget;

    let mut best: Option<RouteState> = None;

    while let Some(state) = queue.pop_front() {
        // States leave the queue in order of round, so once a goal is found
        // the other goals of its round are already queued. A goal that entered
        // a rock is kept in `best` while they are looked at: one that di not
        // is better and is returned at once. The search ends with the round.
        if best.is_some_and(|best| state.round > best.round) {
            break;
        }

        // Checked when a state is popped out of the queue, so that a route
        // starting on a goal is empty. `is_goal` is only called on water
        // cells: the start is checked above, and only water is entered.
        if is_goal(state.cell) {
            if !state.hit_rock {
                return rebuild_route(&predecessors, start_state, state).map_or(SearchOutcome::NoRoute, |route| {
                    SearchOutcome::Found {
                        route,
                        hit_rock: state.hit_rock,
                    }
                });
            }

            if best.is_none() {
                best = Some(state);
            }
        }

        if best.is_some() {
            continue;
        }

        // A state after the last playable round can still be a goal,
        // as it is reached with the last move, but it is not expanded:
        // no action is left. This also bounds the search, since holding
        // would otherwise add a new state every round. Arriving this late
        // is of little use anyway, as mooring takes one more round.
        if state.round > last_round {
            continue;
        }

        let Some(left) = remaining_budget.checked_sub(1) else {
            return SearchOutcome::BudgetExhausted;
        };
        remaining_budget = left;

        let Some(&wind) = winds.get((state.round - start_round) as usize) else {
            continue;
        };

        let Some(next_round) = state.round.checked_add(1) else {
            continue;
        };

        for direction in DIRECTIONS {
            // Wind convention: the returned direction is the one the wind
            // blows towards, and the shut course is the opposite one
            // (`relative_angle == 3`).
            if direction.relative_angle(wind) == 3 {
                continue;
            }

            let neighbour = state.cell.neighbour(direction);

            // Clear water is free. Entering a rock costs half of the initial
            // hull, rounded up, so a second rock would always sink the ship:
            // one at most, and only if allowed. Land and cells outside the
            // map are never entered.
            let next_hit_rock = match map.terrain(neighbour) {
                Some(Terrain::Clear) => state.hit_rock,
                Some(Terrain::Rock) if allow_rock_hit && !state.hit_rock => true,
                _ => continue,
            };

            let next_state = RouteState {
                cell: neighbour,
                round: next_round,
                hit_rock: next_hit_rock,
            };

            if let Entry::Vacant(entry) = predecessors.entry(next_state) {
                entry.insert(state);
                queue.push_back(next_state);
            }
        }

        // Staying in place is allowed and leads to the same cell in the next
        // round, with the same `hit_rock`: staying on a rock costs nothing.
        let wait_state = RouteState {
            cell: state.cell,
            round: next_round,
            hit_rock: state.hit_rock,
        };

        if let Entry::Vacant(entry) = predecessors.entry(wait_state) {
            entry.insert(state);
            queue.push_back(wait_state);
        }
    }

    match best {
        Some(goal) => rebuild_route(&predecessors, start_state, goal).map_or(SearchOutcome::NoRoute, |route| {
            SearchOutcome::Found {
                route,
                hit_rock: goal.hit_rock,
            }
        }),
        None => SearchOutcome::NoRoute,
    }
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
    predecessors: &HashMap<RouteState, RouteState>,
    start_state: RouteState,
    goal_state: RouteState,
) -> Option<Vec<RouteStep>> {
    let mut route = Vec::new();
    let mut current_state = goal_state;

    while current_state != start_state {
        // The `?` should never trigger, as every state
        // was inserted together with its predecessor.
        let previous_state = *predecessors.get(&current_state)?;

        let step = if previous_state.cell == current_state.cell {
            RouteStep::Hold
        } else {
            RouteStep::Move(current_state.cell)
        };

        route.push(step);
        current_state = previous_state;
    }

    route.reverse();
    Some(route)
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
    const ALLOW_ROCK_HIT: bool = false;
    const PARAMS: SearchParams = SearchParams {
        start_round: START_ROUND,
        last_round: LAST_ROUND,
        weather_seed: SEED,
        allow_rock_hit: ALLOW_ROCK_HIT,
        budget: BUDGET,
    };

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

    fn reach_island(map: &impl Map, target: IslandId) -> impl Fn(Cell) -> bool {
        move |cell| NavGoal::ReachIsland(target).is_reached(map, cell)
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
            shortest_path(&map, start, reach_island(&map, target), PARAMS),
            SearchOutcome::Found {
                route: vec![],
                hit_rock: false
            }
        );
    }

    #[test]
    fn starting_from_land() {
        let map = test_map(&ISLANDS);
        // Start on the island cell itself.
        let start = ISLANDS[0].0;

        let target = IslandId(1);

        assert_eq!(
            shortest_path(&map, start, reach_island(&map, target), PARAMS),
            SearchOutcome::NoRoute
        );
    }

    #[test]
    fn starting_from_out_of_bounds() {
        let map = test_map(&ISLANDS);
        let start = Cell { q: 1001, r: 1001 };

        let target = IslandId(1);

        assert_eq!(
            shortest_path(&map, start, reach_island(&map, target), PARAMS),
            SearchOutcome::NoRoute
        );
    }

    #[test]
    fn route_to_distant_island_is_valid() {
        let map = test_map(&ISLANDS);
        let start = Cell { q: 0, r: 0 };
        let target = IslandId(3);

        let SearchOutcome::Found { route, .. } = shortest_path(&map, start, reach_island(&map, target), PARAMS) else {
            panic!("a route to island 3 should exist");
        };

        // It is only checked whether the route is valid and not the length of it
        // as with a pseudo-random wind the exact route length is not known beforehand.
        assert_valid_route(&map, start, target, START_ROUND, LAST_ROUND, SEED, &route);
    }

    #[test]
    fn route_upwind_takes_two_steps() {
        let (map, start, target) = upwind_setup();

        let SearchOutcome::Found { route, .. } = shortest_path(&map, start, reach_island(&map, target), PARAMS) else {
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

        let SearchOutcome::Found { route, .. } = shortest_path(&map, start, reach_island(&map, target), PARAMS) else {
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
                reach_island(&map, target),
                SearchParams {
                    last_round: START_ROUND,
                    ..PARAMS
                }
            ),
            SearchOutcome::NoRoute,
            "with a single action, an island two cells upwind cannot be reached"
        );
    }

    #[test]
    fn route_upwind_with_just_enough_actions_takes_two_steps() {
        let (map, start, target) = upwind_setup();

        let SearchOutcome::Found { route, .. } = shortest_path(
            &map,
            start,
            reach_island(&map, target),
            SearchParams {
                last_round: START_ROUND + 1,
                ..PARAMS
            },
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

        let SearchOutcome::Found { route, .. } = shortest_path(&map, rock.0, reach_island(&map, target), PARAMS) else {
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

        let route = shortest_path(&map, start, reach_island(&map, target), PARAMS);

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

        let SearchOutcome::Found { route, .. } = shortest_path(&map, start, |cell| cell == goal_cell, PARAMS) else {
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
            reach_island(&map, target),
            SearchParams { budget: 0, ..PARAMS },
        );

        assert_eq!(
            outcome,
            SearchOutcome::Found {
                route: vec![],
                hit_rock: false
            },
            "a start that is already a goal needs no expansion"
        );
    }

    #[test]
    fn route_upwind_with_budget_one_is_exhausted() {
        let (map, start, target) = upwind_setup();

        let outcome = shortest_path(
            &map,
            start,
            reach_island(&map, target),
            SearchParams { budget: 1, ..PARAMS },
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
            reach_island(&map, target),
            SearchParams { budget: 10, ..PARAMS },
        );

        // Telling that no route exists means expanding every reachable state
        // up to `LAST_ROUND`, far more than 10.
        assert_eq!(
            outcome,
            SearchOutcome::BudgetExhausted,
            "a small budget runs out before the search can tell that no route exists"
        );
    }

    #[test]
    fn route_with_rock_allowed_avoids_it_when_as_short() {
        let wind = wind_at(SEED, START_ROUND);

        let side = DIRECTIONS
            .iter()
            .find(|direction| direction.relative_angle(wind) == 1)
            .expect("a direction next to the wind should always exist");

        let start = Cell { q: 0, r: 0 };
        let rock = start.neighbour(wind);
        let goal_cell = rock.neighbour(*side);

        let map = test_map(&[(rock, Terrain::Rock)]);

        let SearchOutcome::Found { route, hit_rock } = shortest_path(
            &map,
            start,
            |cell| cell == goal_cell,
            SearchParams {
                allow_rock_hit: true,
                ..PARAMS
            },
        ) else {
            panic!("a route to the goal cell should exist");
        };

        // The goal is `wind` plus `side`, and two steps reach it in either order,
        // whatever the seed: `wind` then `side` over the rock, or `side` then
        // `wind` on clear water. Both courses are open in the first round, where
        // only the one opposite to `wind` is shut, and in the second, as the wind
        // turns at most one step per round. The clear route is as short and costs
        // no hull, so it is the one returned.
        assert_eq!(route.len(), 2, "the goal is two steps away either way");
        assert!(
            !route.contains(&RouteStep::Move(rock)),
            "a route as short as the one over the rock avoids it"
        );
        assert!(!hit_rock, "the route returned enters no rock");
    }

    #[test]
    fn surrounded_island_is_reached_with_rock_allowed() {
        let (map, start, target) = surrounded_island_setup();

        let SearchOutcome::Found { route, hit_rock } = shortest_path(
            &map,
            start,
            reach_island(&map, target),
            SearchParams {
                allow_rock_hit: true,
                ..PARAMS
            },
        ) else {
            panic!("a route to island 3 should exist when a rock may be entered");
        };

        let rocks_entered = route
            .iter()
            .filter(|step| matches!(step, RouteStep::Move(cell) if map.terrain(*cell) == Some(Terrain::Rock)))
            .count();

        // Every cell next to island 3 is a rock, so the route has to enter one,
        // and it never enters more than one.
        assert_eq!(rocks_entered, 1, "the route enters exactly one rock");
        assert!(hit_rock, "the search reports the rock it entered");
    }

    #[test]
    fn route_without_rocks_is_unchanged_with_rock_allowed() {
        let (map, start, target) = upwind_setup();

        let without = shortest_path(&map, start, reach_island(&map, target), PARAMS);
        let with = shortest_path(
            &map,
            start,
            reach_island(&map, target),
            SearchParams {
                allow_rock_hit: true,
                ..PARAMS
            },
        );

        assert_eq!(with, without, "allowing a rock changes nothing on a map without rocks");
    }

    #[test]
    fn reach_island_next_to_island_is_reached() {
        let map = test_map(&ISLANDS);
        let origin = Cell { q: 0, r: 0 };
        let target = IslandId(1);

        assert!(
            NavGoal::ReachIsland(target).is_reached(&map, origin),
            "the origin is next to island 1"
        );
    }

    #[test]
    fn reach_island_two_cells_away_is_not_reached() {
        let map = test_map(&ISLANDS);
        let origin = Cell { q: 0, r: 0 };
        let target = IslandId(1);

        let cell = origin.neighbour(Direction::East);

        assert!(
            !NavGoal::ReachIsland(target).is_reached(&map, cell),
            "cell is not next to island 1"
        );
    }

    #[test]
    fn reach_island_next_to_another_island_is_not_reached() {
        let map = test_map(&ISLANDS);
        let origin = Cell { q: 0, r: 0 };
        let target = IslandId(3);

        assert!(
            !NavGoal::ReachIsland(target).is_reached(&map, origin),
            "origin is not next to island 3"
        );
    }

    #[test]
    fn reach_cell_on_target_is_reached() {
        let map = test_map(&ISLANDS);
        let origin = Cell { q: 0, r: 0 };
        let target = origin;

        assert!(
            NavGoal::ReachCell(target).is_reached(&map, origin),
            "cell reaches itself"
        );
    }

    #[test]
    fn reach_cell_on_neighbour_is_not_reached() {
        let map = test_map(&ISLANDS);
        let origin = Cell { q: 0, r: 0 };
        let target = origin.neighbour(Direction::East);

        assert!(
            !NavGoal::ReachCell(target).is_reached(&map, origin),
            "cell does not reach target"
        );
    }

    #[test]
    fn approach_at_exact_distance_is_reached() {
        let map = test_map(&ISLANDS);
        let origin = Cell { q: 0, r: 0 };
        let target = origin.neighbour(Direction::East).neighbour(Direction::East);

        assert!(
            NavGoal::Approach { target, within: 2 }.is_reached(&map, origin),
            "target is within 2 from origin"
        );
    }

    #[test]
    fn approach_one_cell_too_far_is_not_reached() {
        let map = test_map(&ISLANDS);
        let origin = Cell { q: 0, r: 0 };
        let target = origin.neighbour(Direction::East).neighbour(Direction::East);

        assert!(
            !NavGoal::Approach { target, within: 1 }.is_reached(&map, origin),
            "target is not within 1 from origin"
        );
    }

    #[test]
    fn approach_on_target_is_reached() {
        let map = test_map(&ISLANDS);
        let origin = Cell { q: 0, r: 0 };
        let target = origin;

        assert!(
            NavGoal::Approach { target, within: 2 }.is_reached(&map, origin),
            "origin is within 2 from itself"
        );
    }

    #[test]
    fn flee_at_exact_distance_is_reached() {
        let map = test_map(&ISLANDS);
        let origin = Cell { q: 0, r: 0 };
        let target = origin.neighbour(Direction::East).neighbour(Direction::East);

        assert!(
            NavGoal::Flee {
                from: target,
                at_least: 2
            }
            .is_reached(&map, origin),
            "target is at least 2 away from origin"
        );
    }

    #[test]
    fn flee_one_cell_too_close_is_not_reached() {
        let map = test_map(&ISLANDS);
        let origin = Cell { q: 0, r: 0 };
        let target = origin.neighbour(Direction::East).neighbour(Direction::East);

        assert!(
            !NavGoal::Flee {
                from: target,
                at_least: 3
            }
            .is_reached(&map, origin),
            "target is not at least 3 away from origin"
        );
    }

    #[test]
    fn flee_on_from_cell_is_not_reached() {
        let map = test_map(&ISLANDS);
        let origin = Cell { q: 0, r: 0 };
        let target = origin;

        assert!(
            !NavGoal::Flee {
                from: target,
                at_least: 2
            }
            .is_reached(&map, origin),
            "origin is not at least 2 away from itself"
        );
    }

    #[test]
    fn plan_route_upwind_reaches_goal_in_two_rounds() {
        let (map, start, target) = upwind_setup();

        let plan = plan_route(&map, start, NavGoal::ReachIsland(target), PARAMS);

        assert_eq!(plan.status, RouteStatus::ReachedGoal);

        assert_eq!(plan.eta, Some(2));

        assert_eq!(plan.steps.len(), 2);

        assert!(!plan.hits_rock);
    }

    #[test]
    fn plan_route_with_small_budget_is_exhausted() {
        let (map, start, target) = upwind_setup();

        let plan = plan_route(
            &map,
            start,
            NavGoal::ReachIsland(target),
            SearchParams { budget: 1, ..PARAMS },
        );

        assert_eq!(plan.status, RouteStatus::BudgetExhausted);

        assert_eq!(plan.eta, None);
    }

    #[test]
    fn plan_route_to_surrounded_island_finds_no_route() {
        let (map, start, target) = surrounded_island_setup();

        let plan = plan_route(&map, start, NavGoal::ReachIsland(target), PARAMS);

        assert_eq!(plan.status, RouteStatus::NoRouteWithinHorizon);

        assert_eq!(plan.eta, None);
    }

    #[test]
    fn plan_route_to_surrounded_island_with_rock_allowed_hits_rock() {
        let (map, start, target) = surrounded_island_setup();

        let plan = plan_route(
            &map,
            start,
            NavGoal::ReachIsland(target),
            SearchParams {
                allow_rock_hit: true,
                ..PARAMS
            },
        );

        assert_eq!(plan.status, RouteStatus::ReachedGoal);

        assert!(plan.hits_rock, "every cell next to island 3 is a rock");
    }
}
