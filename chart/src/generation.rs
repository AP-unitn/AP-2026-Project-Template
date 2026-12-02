//! Archipelago generation

use std::collections::BTreeSet;

//dependencies from the Common Code
use common::clues::Clue;
use common::geometry::{Cell, DefaultMap};
use common::shared::{IslandId, Params, Seed};

// delete after the wg merges the conformance branch
use crate::wg::GenError;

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
pub fn generate(seed: Seed, params: &Params) -> Result<World, GenError> {
    let _ = (seed, params); // To delete once used
    Err(GenError::Unsolvable) // placeholder
}
