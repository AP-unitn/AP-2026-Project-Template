//! Archipelago generation

use rand::rngs::ChaCha12Rng; //
use rand::{Rng, SeedableRng};
use std::collections::BTreeSet;

//dependencies from the Common Code
use common::clues::Clue;
use common::geometry::{Cell, DefaultMap};
use common::shared::{IslandId, Params, Seed};

// delete after the wg merges the conformance branch
use crate::wg::GenError;

#[cfg(test)]
mod tests;

/// The world that the generation function produces
#[derive(Debug, Clone)]
pub struct World {
    /// The map of the archipelago
    pub map: DefaultMap,
    /// The treasure cell
    pub treasure: Cell,
    /// The islands of the archipelago sorted by their id
    pub islands: Vec<IslandSpec>,
    /// Seed of thewind
    pub weather_seed: Seed,
}

/// What generation decides about one Island.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IslandSpec {
    /// The idetentifer of the island
    pub id: IslandId,
    /// The cells of land that the Island occupies
    pub footprint: BTreeSet<Cell>,
    /// The full strenght clue
    pub clue: Clue,
    /// The randomness behevior seed for the island generated from the world seed
    pub seed: Seed,
}

/// Generates the Archipelago
/// # Errors
/// Returns a `GenError` if the params are refues or the world not valid
// TODO: make pub(crate) when the Chart::generate calls it
pub fn generate(seed: Seed, params: &Params) -> Result<World, GenError> {
    // checks that the ships cant see each other at the start of the game
    if params.archipelago_radius <= params.vision_range {
        return Err(GenError::VisionRangeTooHigh);
    }

    let (generation_seed, weather_seed) = generate_seeds(seed);
    let _ = (generation_seed, weather_seed, params);

    Err(GenError::Unsolvable) // placeholder
}

/// Splits the game seed into `(generation_seed, weather_seed)`;
///
/// Portable and deterministic: given the same seed it always returns the same pair
///
/// Uses `ChaCha12Rng`: cryptographically secure (the public weather seed does not reveal the
/// generation seed)
fn generate_seeds(seed: Seed) -> (Seed, Seed) {
    let mut generator = ChaCha12Rng::seed_from_u64(seed);
    let generation_seed = generator.next_u64();
    let weather_seed = generator.next_u64();
    (generation_seed, weather_seed)
}
