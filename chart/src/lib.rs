#![deny(unsafe_code)]
#![deny(clippy::pedantic)]

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use chart::GenError;
// use chart::Chart; //TODO: keep an eye on when it will be implemented.
use clues::Clue;
use geometry::{Cell, DefaultMap, Direction, Map, Terrain};
use islandtrait::island::Island;
use rand::{Rng, RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;
use shared::{IslandId, Params, Round, Seed, ShipId};
use views::{Rejection, Report, ShipView, SpectatorView};

const MAX_GEN_ATTEMPTS: u64 = 1000;

#[non_exhaustive]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Action {
    /// Moves the Ship to a neighboring cell.
    Move {
        /// Destination cell.
        to: Cell,
    },

    /// Attempts to moor the Ship at an Island.
    Moor {
        /// Identifier of the Island where the Ship intends to moor.
        island: IslandId,
    },

    /// Requests a Clue from the Island where the Ship is moored.
    AskClue,

    /// Attempts to bombard another Ship.
    Bombard {
        /// Identifier of the Ship being targeted.
        target: ShipId,
    },

    /// Proposes an alliance to another Ship.
    ProposeAlliance {
        /// Identifier of the Ship receiving the proposal.
        to: ShipId,
    },

    /// Accepts an existing alliance proposal.
    AcceptAlliance {
        /// Identifier of the Ship that proposed the alliance.
        proposer: ShipId,
    },

    /// Breaks the Ship's current alliance.
    BreakAlliance,

    /// Declares that the Treasure is located at the Ship's current cell.
    Declare,

    /// Performs no action during the round.
    Hold,
}

pub struct GameChart {
    map: DefaultMap,
    treasure: Cell,
    weather_seed: u64,
    params: Params,
    ships: [ShipState; 6],
    islands: BTreeMap<IslandId, Box<dyn Island>>,
    round: Round,
}

struct ShipState {
    id: ShipId,
    pos: Cell,
    hull: u32,
    clues: Vec<Clue>,
    allies: Vec<ShipId>,
    moored_at: Option<IslandId>,
    sunk_round: Option<Round>,
}

impl ShipState {
    pub fn new_all() -> [Self; 6] {
        [
            ShipState::new(ShipId(0)),
            ShipState::new(ShipId(1)),
            ShipState::new(ShipId(2)),
            ShipState::new(ShipId(3)),
            ShipState::new(ShipId(4)),
            ShipState::new(ShipId(5)),
        ]
    }

    fn new(id: ShipId) -> Self {
        ShipState {
            id,
            pos: Cell { q: 0, r: 0 },
            hull: Params::default().hull_strength,
            allies: Vec::new(),
            clues: Vec::new(),
            moored_at: None,
            sunk_round: None,
        }
    }

    const fn is_sunk(&self) -> bool {
        self.sunk_round.is_some()
    }
}

impl GameChart {
    #[must_use]
    pub fn generate_old(seed: u64, params: &Params) -> Option<Self> {
        //TODO: change return type to Result<Self, GenErr>
        if params.archipelago_radius <= params.vision_range {
            return None;
        }

        let (base_gen_seed, weather_seed) = derive_seeds(seed);

        for attempt in 0..MAX_GEN_ATTEMPTS {
            let mut rng = ChaCha8Rng::seed_from_u64(base_gen_seed.wrapping_add(attempt));

            if let Some((map, treasure)) = generate_map(params, &mut rng) {
                return Some(Self {
                    map,
                    treasure,
                    weather_seed,
                    params: *params,
                    ships: ShipState::new_all(),
                    islands: BTreeMap::new(),
                    round: Round::default(),
                });
            }
        }

        None
    }

    fn ship_state(&self, ship: ShipId) -> Option<&ShipState> {
        self.ships.get(usize::from(ship.0))
    }

    fn afloat_ship_at(&self, cell: Cell) -> Option<ShipId> {
        self.ships.iter().find(|s| !s.is_sunk() && s.pos == cell).map(|s| s.id)
    }

    fn island(&self, id: IslandId) -> Option<&dyn Island> {
        self.islands.get(&id).map(AsRef::as_ref)
    }
}

struct MyValidatedAction {
    action: Action,
    ship_id: ShipId,
}

type ValidatedAction = MyValidatedAction; //TODO: move inside GameChart 

//TODO: add Chart trait to this block
#[allow(unused)]
impl GameChart {
    fn generate(seed: Seed, params: &Params) -> Result<Self, GenError> {
        todo!()
    }

    fn validate(&self, ship: ShipId, action: &Action) -> Result<ValidatedAction, Rejection> {
        todo!()
    }

    fn apply(&mut self, action: ValidatedAction) {
        todo!()
    }

    fn advance_round(&mut self) -> Vec<Report> {
        todo!()
    }

    fn view_for(&self, ship: ShipId) -> Option<ShipView> {
        todo!()
    }

    fn spectator_view(&self) -> SpectatorView {
        todo!()
    }

    fn outcome(&self) -> Option<chart::Outcome> {
        todo!()
    }

    fn params(&self) -> Params {
        todo!()
    }

    fn map(&self) -> &impl Map {
        &self.map
    }

    fn weather_seed(&self) -> Seed {
        self.weather_seed
    }

    fn round(&self) -> Round {
        todo!()
    }

    fn is_sunken(&self, ship_id: ShipId) -> bool {
        todo!()
    }

    fn learn(&mut self, to: ShipId, clues: &[Clue]) {
        todo!()
    }
}

fn derive_seeds(game_seed: u64) -> (u64, u64) {
    let mut master = ChaCha8Rng::seed_from_u64(game_seed);
    let gen_seed = master.next_u64();
    let weather_seed = master.next_u64();
    (gen_seed, weather_seed)
}

fn generate_map<R: Rng>(params: &Params, rng: &mut R) -> Option<(DefaultMap, Cell)> {
    let r = params.archipelago_radius;
    let origin = Cell { q: 0, r: 0 };

    let mut cells: BTreeMap<Cell, Terrain> = origin.disc(r).map(|cell| (cell, Terrain::Clear)).collect();

    let mut forbidden = BTreeSet::new();
    for dir in [
        Direction::East,
        Direction::NorthEast,
        Direction::NorthWest,
        Direction::West,
        Direction::SouthWest,
        Direction::SouthEast,
    ] {
        let (dq, dr) = dir.offset();
        let corner = Cell {
            q: dq * r.cast_signed(),
            r: dr * r.cast_signed(),
        };
        forbidden.insert(corner);
        for n in corner.neighbours() {
            forbidden.insert(n);
        }
    }

    for i in 0..params.island_count {
        place_island(&mut cells, IslandId(i), &forbidden, rng)?;
    }

    for _ in 0..params.cliff_count {
        place_cliff(&mut cells, &forbidden, rng)?;
    }

    for _ in 0..params.rock_count {
        place_rock(&mut cells, &forbidden, rng)?;
    }

    if !is_clear_water_connected(&cells, r) {
        return None;
    }

    let treasure = place_treasure(&cells, &forbidden, rng)?;
    let map = DefaultMap::try_new(r, cells).ok()?;

    Some((map, treasure))
}

fn is_valid_land_cell(cells: &BTreeMap<Cell, Terrain>, cell: Cell, forbidden: &BTreeSet<Cell>) -> bool {
    if forbidden.contains(&cell) {
        return false;
    }
    if cells.get(&cell) != Some(&Terrain::Clear) {
        return false;
    }
    !cell
        .neighbours()
        .into_iter()
        .any(|n| matches!(cells.get(&n), Some(Terrain::Island(_))))
}

fn place_island<R: Rng>(
    cells: &mut BTreeMap<Cell, Terrain>,
    id: IslandId,
    forbidden: &BTreeSet<Cell>,
    rng: &mut R,
) -> Option<()> {
    let candidates: Vec<Cell> = cells
        .keys()
        .copied()
        .filter(|&c| is_valid_land_cell(cells, c, forbidden))
        .collect();

    if candidates.is_empty() {
        return None;
    }

    let first = candidates[rng.random_range(0..candidates.len())];
    let target_size = rng.random_range(1..=3);
    let mut footprint = vec![first];

    while footprint.len() < target_size {
        let mut expansion_candidates = BTreeSet::new();
        for &c in &footprint {
            for n in c.neighbours() {
                if !footprint.contains(&n) && is_valid_land_cell(cells, n, forbidden) {
                    expansion_candidates.insert(n);
                }
            }
        }

        if expansion_candidates.is_empty() {
            break;
        }

        let exp_vec: Vec<Cell> = expansion_candidates.into_iter().collect();
        let next = exp_vec[rng.random_range(0..exp_vec.len())];
        footprint.push(next);
    }

    for c in footprint {
        cells.insert(c, Terrain::Island(id));
    }

    Some(())
}

fn place_cliff<R: Rng>(cells: &mut BTreeMap<Cell, Terrain>, forbidden: &BTreeSet<Cell>, rng: &mut R) -> Option<()> {
    let candidates: Vec<Cell> = cells
        .keys()
        .copied()
        .filter(|&c| is_valid_land_cell(cells, c, forbidden))
        .collect();

    if candidates.is_empty() {
        return None;
    }

    let chosen = candidates[rng.random_range(0..candidates.len())];
    cells.insert(chosen, Terrain::Cliff);
    Some(())
}

fn place_rock<R: Rng>(cells: &mut BTreeMap<Cell, Terrain>, forbidden: &BTreeSet<Cell>, rng: &mut R) -> Option<()> {
    let candidates: Vec<Cell> = cells
        .iter()
        .filter(|&(c, t)| *t == Terrain::Clear && !forbidden.contains(c))
        .map(|(&c, _)| c)
        .collect();

    if candidates.is_empty() {
        return None;
    }

    let chosen = candidates[rng.random_range(0..candidates.len())];
    cells.insert(chosen, Terrain::Rock);
    Some(())
}

fn is_clear_water_connected(cells: &BTreeMap<Cell, Terrain>, radius: u32) -> bool {
    let total_clear = cells.values().filter(|&&t| t == Terrain::Clear).count();
    if total_clear == 0 {
        return false;
    }

    let start = Cell {
        q: radius.cast_signed(),
        r: 0,
    };
    if cells.get(&start) != Some(&Terrain::Clear) {
        return false;
    }

    let mut visited = BTreeSet::new();
    let mut queue = VecDeque::new();
    visited.insert(start);
    queue.push_back(start);

    while let Some(current) = queue.pop_front() {
        for neighbour in current.neighbours() {
            if cells.get(&neighbour) == Some(&Terrain::Clear) && visited.insert(neighbour) {
                queue.push_back(neighbour);
            }
        }
    }

    visited.len() == total_clear
}

fn place_treasure<R: Rng>(cells: &BTreeMap<Cell, Terrain>, forbidden: &BTreeSet<Cell>, rng: &mut R) -> Option<Cell> {
    let candidates: Vec<Cell> = cells
        .iter()
        .filter(|&(&c, &t)| {
            t == Terrain::Clear
                && !forbidden.contains(&c)
                && !c
                    .neighbours()
                    .into_iter()
                    .any(|n| matches!(cells.get(&n), Some(Terrain::Island(_) | Terrain::Cliff)))
        })
        .map(|(&c, _)| c)
        .collect();

    if candidates.is_empty() {
        return None;
    }

    Some(candidates[rng.random_range(0..candidates.len())])
}
