//! Routing of the Ship: plans the shortest route towards a goal, taking
//! wind, holds, rocks and the last playable round into account.
//!
//! [`plan_route`] is the entry point; [`shortest_path`] is the search behind it.

use geometry::{Cell, Map, Terrain};
use shared::{IslandId, Round, Seed};

use crate::world::{GameSnapshot, StaticWorld};

mod search;

use search::{DIRECTIONS, SearchOutcome, shortest_path};

/// Where a route should lead: each goal decides which cells end the route.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "The coordinator does not call the routing yet")
)]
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
    /// exist, so a search with a larger budget may find it.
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
    /// Whether the route may enter one rock (see [`shortest_path`]). A shorter
    /// route through a rock is then preferred to a longer one that avoids it.
    pub(crate) allow_rock_hit: bool,
    /// The largest number of nodes the search may expand.
    pub(crate) budget: usize,
}

impl SearchParams {
    /// Builds the parameters of a search that starts in the current round
    /// of `snapshot` and may last until the round cap of the game.
    ///
    /// The weather seed is taken from `world`, and `budget` is copied unchanged.
    /// A rock may be entered only if the caller allows it with `allow_rock_hit`
    /// and the ship would survive the hit, that is its current hull is greater
    /// than the rock damage: otherwise `allow_rock_hit` is set to `false`.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "The coordinator does not call the routing yet")
    )]
    pub(crate) fn from_world(
        world: &StaticWorld,
        snapshot: &GameSnapshot,
        allow_rock_hit: bool,
        budget: usize,
    ) -> Self {
        Self {
            start_round: snapshot.round(),
            last_round: world.params().round_cap,
            weather_seed: world.weather_seed(),
            allow_rock_hit: allow_rock_hit && snapshot.me().hull() > world.params().rock_damage(),
            budget,
        }
    }
}

/// Plans a route from `start` towards `goal`, taking the fewest rounds.
///
/// This is the entry point of the routing: it turns `goal` into the
/// condition used by [`shortest_path`], and the outcome of the search
/// into a [`NavigationPlan`]. `occupied` and `params` are passed on unchanged: see
/// [`SearchParams`] and [`shortest_path`] for rounds, wind, rocks and `budget`.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "The coordinator does not call the routing yet")
)]
pub(crate) fn plan_route(
    map: &impl Map,
    start: Cell,
    goal: NavGoal,
    occupied: &[Cell],
    params: SearchParams,
) -> NavigationPlan {
    let outcome = shortest_path(map, start, |cell| goal.is_reached(map, cell), occupied, params);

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

/// Returns the cells the ship can move to in the current round of `snapshot`.
///
/// A cell is returned when it is a neighbour of the ship, it is water inside
/// the map, the course to it is not shut by the wind of `snapshot`, and no
/// visible ship is in it. Rocks are water, so they are returned too: entering
/// one is legal, only costly, and checking for them is left to the caller.
///
/// The cells follow a fixed order of directions, so the result is
/// deterministic. It is empty when the ship cannot move at all.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "The coordinator does not call the routing yet")
)]
pub(crate) fn legal_moves(world: &StaticWorld, snapshot: &GameSnapshot) -> Vec<Cell> {
    let wind = snapshot.wind();

    let here = snapshot.me().position();

    let mut moves = vec![];

    for direction in DIRECTIONS {
        let neighbour = here.neighbour(direction);

        let is_neighbour_water = world.map().is_water(neighbour);
        let is_neighbour_upwind = direction.relative_angle(wind) == 3;
        let is_neighbour_occupied = snapshot.visible_ships().iter().any(|ship| ship.position() == neighbour);

        if is_neighbour_water && !is_neighbour_upwind && !is_neighbour_occupied {
            moves.push(neighbour);
        }
    }

    moves
}

/// One action of a route, taking one round.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum RouteStep {
    /// Move to this cell, a neighbour of the current one.
    Move(Cell),
    /// Stay in the current cell.
    Hold,
}

#[cfg(test)]
mod tests;
