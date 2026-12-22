//! Ship slots and the `HoldShip` stub.

use admiralty::protocol::WelcomeMap;
use admiralty::{ShipMain, ship_main};
use common::geometry::Map;
use common::messages::harness_prelude::{
    Action, AdmiraltyToShip, CommsOutcome, ShipChannelManager, ShipMessageManager, ShipToAdmiralty,
};
use common::shiptrait::ship_trait::ShipTrait;

/// A `ShipMain` that always replies with `Hold`.
#[must_use]
pub fn hold() -> ShipMain<WelcomeMap> {
    ship_main::<WelcomeMap, HoldShip<WelcomeMap>>()
}

/// Stub ship that answers every round with `Hold` and returns at `GameOver`.
pub struct HoldShip<M: Map + Clone + PartialEq + Send> {
    channels: ShipChannelManager<M>,
}

// manual Debug because ShipChannelManager doesn't implement it
impl<M: Map + Clone + PartialEq + Send> std::fmt::Debug for HoldShip<M> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HoldShip").finish_non_exhaustive()
    }
}

impl<M: Map + Clone + PartialEq + Send> ShipTrait<M> for HoldShip<M> {
    fn new(channels: ShipChannelManager<M>) -> Self {
        Self { channels }
    }

    fn run(&mut self) {
        loop {
            match self.channels.receive_from_admiralty() {
                CommsOutcome::Success(Some(AdmiraltyToShip::RoundOpen { round, token, .. })) => {
                    let _ = self.channels.send_to_admiralty(ShipToAdmiralty::Submit {
                        round,
                        token,
                        action: Action::Hold,
                        outbox: Vec::new(),
                    });
                }
                CommsOutcome::Success(Some(AdmiraltyToShip::GameOver { .. })) | CommsOutcome::NonExistent => return,
                _ => {}
            }
        }
    }
}
