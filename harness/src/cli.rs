//! Game configuration: what a game is played with, and its defaults.

use common::shared::{Params, Seed, TurnMode};

/// The default game seed: the ASCII bytes of "RustDoIt", fixed so bare runs are reproducible.
pub const DEFAULT_SEED: Seed = 0x5275_7374_446F_4974;

/// The settings of one game. Its defaults are the WG defaults of [`Params`].
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Config {
    /// The game seed: the same seed and settings give the same game.
    pub seed: Seed,
    /// How Ships act within a round.
    pub mode: TurnMode,
    /// The size and length of the game.
    pub params: Params,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            seed: DEFAULT_SEED,
            mode: TurnMode::Simultaneous,
            params: Params::default(),
        }
    }
}
