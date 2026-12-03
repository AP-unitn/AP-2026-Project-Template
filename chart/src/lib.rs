#![deny(unsafe_code)]
#![deny(clippy::pedantic)]

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use geometry::{Cell, DefaultMap, Direction, Terrain};
use rand::{Rng, RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;
use shared::{IslandId, Params};

const MAX_GEN_ATTEMPTS: u64 = 1000;

pub struct GameChart {
    pub map: DefaultMap,
    pub treasure: Cell,
    pub weather_seed: u64,
    pub params: Params,
}

impl GameChart {
    #[must_use]
    pub fn generate(seed: u64, params: &Params) -> Option<Self> {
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
                });
            }
        }

        None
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
