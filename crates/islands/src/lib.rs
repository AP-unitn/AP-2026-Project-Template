#![deny(unsafe_code)]
#![deny(clippy::pedantic)]

//asked other groups, the cleanest way to have multiple islands with different
// behaviours might be a single crate (only 1 lib.rs) with multiple module files (1 per island)

// mockup island for testing purposes
mod clions_island_01;
pub mod clions_mockup_island;
pub use clions_island_01::ClionsIsland01;
