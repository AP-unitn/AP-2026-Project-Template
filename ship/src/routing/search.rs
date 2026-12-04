//! The search behind [`plan_route`](super::plan_route): an A* search over
//! the cell and whether a rock has been entered, which keeps only the
//! earliest round in which each of them is reached.

use super::{RouteStep, SearchParams};
use geometry::{Cell, Direction, Map, Terrain};
use shared::Round;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use wind::wind_at;

/// Fixed order: it decides which of several equally short
/// routes is returned, keeping the result deterministic.
pub(super) const DIRECTIONS: [Direction; 6] = [
    Direction::East,
    Direction::NorthEast,
    Direction::NorthWest,
    Direction::West,
    Direction::SouthWest,
    Direction::SouthEast,
];

/// Result of a search by [`shortest_path`].
#[derive(Debug, PartialEq, Eq)]
pub(super) enum SearchOutcome {
    /// A shortest route to a goal, one step per round, starting from
    /// `start_round`. Empty if the start is already a goal.
    /// `hit_rock` tells whether the route enters a rock.
    Found { route: Vec<RouteStep>, hit_rock: bool },
    /// The expansion budget ran out before a goal was found. A route may
    /// still exist.
    ///
    /// `partial` is the shortest route to the expanded node with the smallest
    /// `estimate`, that is the one that looked closest to a goal, starting from
    /// `start_round`. It is empty if no node looked closer than the start.
    /// `hit_rock` tells whether it enters a rock.
    BudgetExhausted { partial: Vec<RouteStep>, hit_rock: bool },
    /// No goal can be reached within the horizon. The search explored every
    /// reachable node, or the start cell is not a water cell.
    NoRoute,
}

/// A node of the search: where the ship is, and whether the route
/// has already entered a rock.
///
/// The round is not part of the node. Holding is always allowed, so
/// reaching a node earlier is never worse than reaching it later: from
/// the earlier round the ship can wait and be in the very same situation.
/// The search therefore keeps, for each node, only the earliest round in
/// which it is reached. `hit_rock` stays in the node, since neither side
/// is always better: a route that has not entered a rock may still enter
/// one, but a route through a rock may arrive sooner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct RouteNode {
    cell: Cell,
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
/// `occupied` lists the cells where other ships are now. The first step
/// never moves into one of them, since such a move would be rejected.
/// The later steps ignore them, because the other ships move too: the
/// route is meant to be planned again in each round, with fresh positions.
///
/// `allow_rock_hit` lets the route enter one rock. A rock takes half of the
/// initial hull, rounded up, so a second one would always sink the ship:
/// a route never enters more than one. Pass `true` only if the ship survives
/// one hit. Starting on a rock or staying on it costs nothing, so `start`
/// may itself be a rock.
///
/// With `allow_rock_hit`, the rock only breaks ties: among routes of the
/// same length one that avoids rocks is preferred, but a shorter route
/// through a rock is always chosen over a longer one around it. To weigh
/// the rounds saved against the hull, search again without `allow_rock_hit`
/// and compare the two routes.
///
/// Waiting is not a node of its own: from a node, each direction is taken
/// in the first round the wind allows it ([`first_departure`]), and
/// the rounds spent waiting become [`RouteStep::Hold`] steps in the route.
/// Moves can thus take more than one round, so the nodes wait in a priority
/// queue rather than in a plain queue.
///
/// `estimate` guides the search towards the goal, as in A*: the node popped
/// next is the one with the smallest round of arrival plus `estimate` of its
/// cell, that is the earliest round in which a route through it could reach
/// a goal. The estimate must never exceed the rounds still needed from a
/// cell, and must be zero on every goal: otherwise the route found may be
/// longer than the shortest one. Passing `|_| 0` is always correct, and
/// turns the search into Dijkstra's algorithm, which looks at more nodes.
///
/// `budget` is the largest number of nodes the search may expand:
/// it bounds the work, not the result. Among equally short routes the
/// same one is always returned.
///
/// When the budget runs out, the search returns a partial route instead:
/// the shortest one to the node with the smallest `estimate` among those
/// it looked at. Among equal estimates it prefers a node reached without
/// entering a rock, then the earliest one. This is only a guess: the cell
/// that looks closest may lie in a bay closed by land, with the true route
/// going elsewhere. It is meant to be followed for a round or two and
/// planned again, as every route is.
///
/// Returns [`SearchOutcome::Found`] with the route, [`SearchOutcome::BudgetExhausted`]
/// with the partial route if the budget runs out first, or
/// [`SearchOutcome::NoRoute`] if no goal can be reached within `last_round`
/// or `start` is not a water cell.
pub(super) fn shortest_path(
    map: &impl Map,
    start: Cell,
    is_goal: impl Fn(Cell) -> bool,
    estimate: impl Fn(Cell) -> u32,
    occupied: &[Cell],
    params: SearchParams,
) -> SearchOutcome {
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

    let start_node = RouteNode {
        cell: start,
        hit_rock: false,
    };

    // The earliest round in which each node is reached so far, that is the
    // round in which the ship can take its next action there.
    let mut arrivals: HashMap<RouteNode, Round> = HashMap::from([(start_node, start_round)]);
    // `start_node` is its own predecessor. This stops the path reconstruction.
    let mut predecessors = HashMap::from([(start_node, start_node)]);

    let priority = start_round.saturating_add(estimate(start));
    // Each item is (priority, round of arrival, counter, node), where the
    // priority is the arrival plus `estimate`. `BinaryHeap` pops the largest
    // item, so `Reverse` makes it pop the smallest priority first. Among equal
    // priorities the earlier arrival leaves first: this is what lets the
    // goals of a round be looked at before the search stops (see `best`
    // below). `counter` grows with every push, so among nodes otherwise equal
    // the one pushed first leaves first, which keeps the result deterministic,
    // in the order of `DIRECTIONS`.
    let mut heap: BinaryHeap<Reverse<(u32, Round, u64, RouteNode)>> =
        BinaryHeap::from([Reverse((priority, start_round, 0, start_node))]);

    let mut counter: u64 = 0;

    let mut remaining_budget = budget;

    let mut best: Option<(RouteNode, Round)> = None;
    // The node that looked closest to a goal so far, for the partial route
    // returned if the budget runs out. It is compared as (estimate, hit_rock,
    // arrival, node), so the smallest estimate wins, then a node without a
    // rock (`false < true`), then the earliest arrival. The node itself only
    // makes the choice deterministic. It starts from the start node, so a
    // partial route always exists, and it is empty if nothing beats the start.
    let mut closest = (estimate(start), false, start_round, start_node);

    while let Some(Reverse((priority, round, _, node))) = heap.pop() {
        // A node is pushed again whenever an earlier arrival is found, and the
        // older copies are left in the heap. They are skipped here: the node
        // was already handled with its earliest round.
        if arrivals.get(&node).is_some_and(|&known| round > known) {
            continue;
        }

        // Updated when a node is popped, not when it is pushed: its arrival
        // is then final, so the partial route to it is the shortest one. The
        // heap alone would not do, as it is not ordered by estimate, and the
        // closest node may already have left it (e.g. a cell close to the goal
        // but behind land).
        closest = closest.min((estimate(node.cell), node.hit_rock, round, node));

        // A goal that entered a rock is kept in `best` while the other goals
        // of its round are looked at: one that did not is better and is
        // returned at once. The estimate is zero on a goal, so the priority of
        // a goal is its round. Nodes leave the heap in order of priority, so
        // once the priority goes past the round of `best`, no goal of that
        // round is left, and the search ends. Among equal priorities earlier
        // arrivals leave first, so the nodes leading to such goals have
        // already been expanded when `best` is found.
        // Longer routes that avoid rocks are not looked for: see `allow_rock_hit`.
        if best.is_some_and(|(_, best_round)| priority > best_round) {
            break;
        }

        // Checked when a node is popped out of the heap, so that a route
        // starting on a goal is empty. `is_goal` is only called on water
        // cells: the start is checked above, and only water is entered.
        if is_goal(node.cell) {
            if !node.hit_rock {
                return found(&predecessors, &arrivals, start_node, node);
            }

            if best.is_none() {
                best = Some((node, round));
            }
        }

        if best.is_some() {
            continue;
        }

        // A node reached after the last playable round can still be a goal,
        // as it is reached with the last move, but it is not expanded:
        // no action is left. Arriving this late is of little use anyway,
        // as mooring takes one more round.
        if round > last_round {
            continue;
        }

        let Some(left) = remaining_budget.checked_sub(1) else {
            // As in `found`, a route that cannot be rebuilt, which cannot
            // happen, becomes an empty one: the ship holds.
            let (_, _, _, node) = closest;

            return SearchOutcome::BudgetExhausted {
                partial: rebuild_route(&predecessors, start_node, node, &arrivals).unwrap_or_default(),
                hit_rock: node.hit_rock,
            };
        };
        remaining_budget = left;

        for direction in DIRECTIONS {
            let neighbour = node.cell.neighbour(direction);

            // Only the first step avoids the cells of the other ships: from
            // the start, an occupied cell may be entered from the next round
            // on, after holding, since the ship may have moved away by then.
            let from = if round == start_round && occupied.contains(&neighbour) {
                match start_round.checked_add(1) {
                    Some(next) => next,
                    None => continue,
                }
            } else {
                round
            };

            // `depart` is the round of the move: the rounds before it, from
            // `round` on, are spent holding. `None` means that the wind shuts
            // this direction until the last round.
            let Some(depart) = first_departure(&winds, start_round, from, last_round, direction) else {
                continue;
            };

            // Clear water is free. Entering a rock costs half of the initial
            // hull, rounded up, so a second rock would always sink the ship:
            // one at most, and only if allowed. Land and cells outside the
            // map are never entered.
            let next_hit_rock = match map.terrain(neighbour) {
                Some(Terrain::Clear) => node.hit_rock,
                Some(Terrain::Rock) if allow_rock_hit && !node.hit_rock => true,
                _ => continue,
            };

            let next_node = RouteNode {
                cell: neighbour,
                hit_rock: next_hit_rock,
            };

            let Some(arrival) = depart.checked_add(1) else {
                continue;
            };

            // Only a strictly earlier arrival replaces the known one: with
            // equal rounds the first route found is kept, so the result
            // does not depend on anything but the order of the search.
            if arrivals.get(&next_node).is_none_or(|&known| arrival < known) {
                arrivals.insert(next_node, arrival);
                predecessors.insert(next_node, node);
                counter += 1;
                let next_priority = arrival.saturating_add(estimate(neighbour));
                heap.push(Reverse((next_priority, arrival, counter, next_node)));
            }
        }
    }

    match best {
        Some((goal, _)) => found(&predecessors, &arrivals, start_node, goal),

        None => SearchOutcome::NoRoute,
    }
}

/// Rebuilds the route that reaches `goal` by following `predecessors`
/// backwards until `start`.
///
/// Every link between two nodes is one move, taken in the round before the
/// arrival in the later node. The rounds between the arrival in the earlier
/// node and that move are spent holding, so the move is preceded by one
/// [`RouteStep::Hold`] for each of them. The route excludes the start and
/// is empty when `goal` is `start`.
///
/// Returns `None` if some node on the way has no predecessor or no arrival.
/// This cannot happen with the maps built by [`shortest_path`], where every
/// node is inserted together with its predecessor and its arrival.
fn rebuild_route(
    predecessors: &HashMap<RouteNode, RouteNode>,
    start: RouteNode,
    goal: RouteNode,
    arrivals: &HashMap<RouteNode, Round>,
) -> Option<Vec<RouteStep>> {
    let mut route = Vec::new();
    let mut current = goal;

    while current != start {
        // The `?` should never trigger, as every node was inserted
        // together with its predecessor and its arrival.
        let previous = *predecessors.get(&current)?;

        let current_round = *arrivals.get(&current)?;
        let previous_round = *arrivals.get(&previous)?;

        // The route is built backwards and reversed at the end, so the move
        // is pushed before the holds that come before it. A node is always
        // reached at least one round after its predecessor, so the number
        // of holds never underflows.
        route.push(RouteStep::Move(current.cell));
        for _ in 0..current_round - previous_round - 1 {
            route.push(RouteStep::Hold);
        }

        current = previous;
    }

    route.reverse();
    Some(route)
}

// Added to keep `shortest_path` within the length allowed by
// `clippy::too_many_lines`.
/// Returns the outcome of a search that reached `goal`: the route to it,
/// rebuilt by [`rebuild_route`], and whether it entered a rock.
///
/// Returns [`SearchOutcome::NoRoute`] if the route cannot be rebuilt, which
/// cannot happen with the maps built by [`shortest_path`]. This keeps the
/// ship running instead of panicking.
fn found(
    predecessors: &HashMap<RouteNode, RouteNode>,
    arrivals: &HashMap<RouteNode, Round>,
    start: RouteNode,
    goal: RouteNode,
) -> SearchOutcome {
    rebuild_route(predecessors, start, goal, arrivals).map_or(SearchOutcome::NoRoute, |route| SearchOutcome::Found {
        route,
        hit_rock: goal.hit_rock,
    })
}

/// Returns the first round from `from` to `last_round`, both included,
/// in which the wind does not shut `direction`, or `None` if there is none.
///
/// `winds` holds the wind of each round from `start_round` on, and `from`
/// must not be before `start_round`. The wind blows towards the direction
/// it names, so the shut course is the opposite one (`relative_angle == 3`).
fn first_departure(
    winds: &[Direction],
    start_round: Round,
    from: Round,
    last_round: Round,
    direction: Direction,
) -> Option<Round> {
    (from..=last_round).find(|&round| {
        winds
            .get((round - start_round) as usize)
            .is_some_and(|&wind| wind.relative_angle(direction) != 3)
    })
}
