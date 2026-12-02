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
mod tests;
