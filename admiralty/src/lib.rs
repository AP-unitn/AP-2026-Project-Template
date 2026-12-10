//! - [`protocol`]: messages and the `Chart` interface (provisional, see there);
//! - [`conflict_order`]: the order of a round (WG decision #63);
//! - [`engine`]: every rule of the Admiralty, pure and deterministic;
//! - [`transport`]: threads, crossbeam channels and deadlines;
//! - [`record`]: the typed game record and its replay;
//! - [`play`]: builds the channels, spawns one thread per Ship and runs the game.

pub mod conflict_order;
pub mod engine;
pub mod protocol;
pub mod record;
pub mod transport;

use common::shared::{Params, Seed, ShipId};
use crossbeam_channel::{Receiver, Sender, bounded};

use crate::engine::Engine;
use crate::protocol::{CartographerToAdmiralty, Chart, ShipToAdmiralty, ToCartographer, ToShip, TurnMode};
use crate::transport::{CartographerLink, ShipLink};

/// Capacity of every channel. Bounded, so a Ship that floods only fills its own channel.
pub const CHANNEL_CAPACITY: usize = 16;

/// The code of one Ship: it gets its id and only its own two endpoints.
pub type ShipMain<C> = Box<dyn FnOnce(ShipId, Receiver<ToShip<C>>, Sender<ShipToAdmiralty>) + Send>;

/// The Cartographer's endpoints, as the Cartographer sees them.
pub type CartographerEnds<C> = (Receiver<ToCartographer<C>>, Sender<CartographerToAdmiralty>);

/*The harness. `ships[i]` plays `ShipId(i)`; each gets a thread named `ship-i`
and only its own two endpoints, so no Ship can read another's channel.
Ship threads are not joined: a Ship that never returns cannot hold up the
end of the game. A thread that cannot be spawned, or that panics, drops its
endpoints, and the transport treats that Ship as holding.*/
/// Generates the world, spawns one thread per Ship, runs the game in `mode` and
/// returns the finished engine ([`Engine::record`], [`Engine::history`]).
///
/// Ships beyond the sixth are ignored; a missing Ship holds every round.
///
/// # Errors
/// The Chart's generation error; no thread is spawned in that case.
pub fn play<C: Chart>(
    seed: Seed,
    params: &Params,
    mode: TurnMode,
    ships: Vec<ShipMain<C>>,
    cartographer: Option<CartographerLink<C>>,
) -> Result<Engine<C>, C::GenError> {
    let engine = Engine::<C>::start(seed, params, mode)?;
    let mut links = Vec::new();
    for (ship, main) in ShipId::ALL.into_iter().zip(ships) {
        let (to_ship, ship_rx) = bounded(CHANNEL_CAPACITY);
        let (ship_tx, from_ship) = bounded(CHANNEL_CAPACITY);
        links.push(ShipLink {
            ship,
            to_ship,
            from_ship,
        });
        let spawned = std::thread::Builder::new()
            .name(format!("ship-{}", ship.0))
            .spawn(move || main(ship, ship_rx, ship_tx));
        if spawned.is_err() {
            log::warn!(target: "admiralty", "ship {}: thread could not be spawned, it holds", ship.0);
        }
    }
    Ok(transport::run(engine, links, cartographer))
}

/*Bounded like the Ships' channels: a slow Cartographer loses states (they
are `try_send`), it never slows the game down.*/
/// A pair of bounded channels for a Cartographer: the Admiralty's side, to pass
/// to [`play`], and the Cartographer's side, for its own thread.
#[must_use]
pub fn cartographer_channels<C: Chart>() -> (CartographerLink<C>, CartographerEnds<C>) {
    let (to_cartographer, cart_rx) = bounded(CHANNEL_CAPACITY);
    let (cart_tx, from_cartographer) = bounded(CHANNEL_CAPACITY);
    (
        CartographerLink {
            to_cartographer,
            from_cartographer,
        },
        (cart_rx, cart_tx),
    )
}
