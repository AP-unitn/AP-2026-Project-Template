use std::collections::BTreeMap;

use common::{
    clues::Clue,
    conformance::{Chart, GenError},
    geometry::{Cell, DefaultMap, Map},
    islandtrait::island::Island,
    messages::harness_prelude::{self, Action, Outcome},
    shared::{self, Params, Round, Seed, ShipId},
    views::{
        Rejection, Report,
        ShipStatus::{self},
        ShipView, SpectatorView,
    },
};

use crate::{generation::generate_map, params::check_params, seeds::derive};

/// Struct used as our [`ValidatedAction`] type.
///
/// It has no public constructor as per the protocol §8.1.
#[derive(Debug)]
struct ShipAction {
    /// [`ShipId`] of the ship performing the action
    ship: ShipId,

    /// Action performed by the ship
    action: Action,
}

/// Concrete implementation of the [`Chart`] trait.
///
/// Holds the current state of the game and handles
/// the randomized conflict ordering.
struct ChartState {
    /// Tuple containing the current map for the game and the [`Cell`] containing the treasure
    map: (DefaultMap, Cell),

    /// Configuration that the game is initialized with.
    ///
    /// Validated during construction with [`ChartState::generate`]
    params: Params,

    /// Current round number, initialized as 1.
    round: Round,

    weather_seed: u64,

    /// Map containing all the ships in play.
    ///
    /// Ships are not removed from this upon sinking.
    ships: BTreeMap<ShipId, ShipStatus>,

    /// Vector containing all the Islands in play.
    islands: Vec<Box<dyn Island>>,

    /// Vector containing tuples representing alliance requests that have
    /// not yet been accepted or denied.
    ///
    /// The first value in the tuple represents the ship that has initiated
    /// the alliance request, while the second one represent the ship
    /// receiving it.
    pending_alliance_proposals: Vec<(ShipId, ShipId)>,

    /// Vector containing all 6 of the [`ShipId`] in a random order,
    /// used to resolve conflict as per the protocol §13.2.
    ///
    /// The vector is initialized using a random order and is randomised to
    /// a random permutation of itself after every round using the [`shuffle_conflict_order()`]
    /// method.
    conflict_order: Vec<[ShipId; 6]>,
}

impl ChartState {
    /// Randomize the order of ships in the [`conflict_order`] vector.
    ///
    /// Uses a seed derived from the weather seed and the current round number
    /// to ensure deterministic behavior.
    fn shuffle_conflict_order(&mut self) {
        todo!()
    }
}

impl Chart for ChartState {
    type ValidatedAction = ShipAction;

    fn generate(seed: Seed, params: &Params) -> Result<Self, GenError> {
        check_params(params)?;

        let mut streams = derive(seed);

        let map = match generate_map(params, &mut streams.generation) {
            Ok(m) => m,
            Err(e) => {
                return Err(e);
            }
        };

        Ok(Self {
            map,
            params: *params,
            round: 1,
            weather_seed: streams.weather,
            ships: todo!(),
            islands: todo!(),
            pending_alliance_proposals: todo!(),
            conflict_order: todo!(),
        })
    }

    fn validate(&self, ship: ShipId, action: &harness_prelude::Action) -> Result<Self::ValidatedAction, Rejection> {
        todo!()
    }

    fn apply(&mut self, action: Self::ValidatedAction) {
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

    fn outcome(&self) -> Option<Outcome> {
        todo!()
    }

    fn params(&self) -> shared::Params {
        self.params
    }

    fn map(&self) -> &impl Map {
        &self.map.0
    }

    fn weather_seed(&self) -> Seed {
        self.weather_seed
    }

    fn round(&self) -> shared::Round {
        self.round
    }

    fn is_sunken(&self, ship_id: ShipId) -> bool {
        // Default to false if the given [`ShipId`] is not found
        self.ships
            .get(&ship_id)
            .is_some_and(|s| matches!(s, ShipStatus::Sunk { .. }))
    }

    fn learn(&mut self, to: ShipId, clues: &[Clue]) {
        // This is only for the chart, the learning of
        // a clue should still be reported to the Admiralty
        if let Some(ShipStatus::Afloat { owned_clues, .. }) = self.ships.get_mut(&to) {
            for c in clues {
                owned_clues.insert(*c);
            }
        }
    }
}
