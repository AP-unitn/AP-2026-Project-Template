//! Every rule goes through [`Engine`]; this module only moves messages
//! and measures time. Its promises:
//! - it never panics and never blocks on a Ship: every receive has a deadline,
//!   every send to a Ship is `try_send`;
//! - one `Select` waits on every Ship still expected *and* on the Cartographer,
//!   so a round lasts at most one deadline however many Ships are slow, and the
//!   Cartographer's commands are read while submissions are being collected;
//! - a submission already waiting when the deadline expires still counts:
//!   after the timeout every expected Ship is read once more without waiting;
//! - a Ship whose channel disconnects (its thread ended or panicked) holds for
//!   the rest of the game and is never waited for again;
//! - a message to a Ship whose channel is full is dropped, except
//!   `GameOver`, which is retried for one deadline: a Ship that never learns
//!   the game is over could wait for ever;
//! - the Cartographer is optional: absent or disconnected, the game goes on.

use std::collections::hash_map::RandomState;
use std::collections::{BTreeMap, BTreeSet};
use std::hash::BuildHasher;
use std::time::{Duration, Instant};

use common::shared::{Round, ShipId};
use crossbeam_channel::{Receiver, Select, Sender, TryRecvError, TrySendError};
use log::{debug, info, warn};

use crate::engine::{Engine, Outgoing};
use crate::protocol::{
    AdmiraltyToShip, CartographerToAdmiralty, Chart, ShipToAdmiralty, ToCartographer, ToShip, TurnMode,
};

/// The Admiralty's two endpoints for one Ship.
#[derive(Debug)]
pub struct ShipLink<C: Chart> {
    /// Which Ship this link belongs to.
    pub ship: ShipId,
    /// Admiralty => Ship.
    pub to_ship: Sender<ToShip<C>>,
    /// Ship => Admiralty.
    pub from_ship: Receiver<ShipToAdmiralty>,
}

/// The Admiralty's two endpoints for the Cartographer.
#[derive(Debug)]
pub struct CartographerLink<C: Chart> {
    /// Admiralty → Cartographer.
    pub to_cartographer: Sender<ToCartographer<C>>,
    /// Cartographer → Admiralty.
    pub from_cartographer: Receiver<CartographerToAdmiralty>,
}

/*Token nonces. `RandomState` draws its keys from the operating system once per
process; hashing a counter with them gives numbers a Ship cannot predict.
This is not game randomness: tokens never change the rules, so they need not
be reproducible (the replay of part 1 does not use them).*/
struct Mint {
    keys: RandomState,
    counter: u64,
}

impl Mint {
    fn new() -> Self {
        Self {
            keys: RandomState::new(),
            counter: 0,
        }
    }

    fn next(&mut self) -> u64 {
        self.counter = self.counter.wrapping_add(1);
        self.keys.hash_one(self.counter)
    }
}

/* What the Cartographer controls. `step` means "play one round, then pause";
`next_mode` takes effect at the start of the next round.*/
struct Control {
    paused: bool,
    step: bool,
    deadline_ms: u32,
    next_mode: Option<TurnMode>,
}

/*Everything `run` carries around, so the helpers take one argument instead of six.
`dead`: Ships whose channel disconnected; they are never written to or waited for again.*/
struct Wires<C: Chart> {
    links: BTreeMap<ShipId, ShipLink<C>>,
    cart: Option<CartographerLink<C>>,
    dead: BTreeSet<ShipId>,
    control: Control,
}

// What one `select` produced, taken out so the `Select` borrows end before acting.
enum Event {
    Command(Option<CartographerToAdmiralty>),
    Ship(ShipId, Option<ShipToAdmiralty>),
}

/*The main loop. Each round: read pending commands, wait while paused, apply a
mode change, then `begin_round` => `open_for` => `submit` => `finish_round`.
 Simultaneous opens every Ship and collects until one deadline,
then submits in conflict order; Sequential opens, collects and submits one
 Ship at a time, in the same order.*/
/// Runs a whole game and returns the finished engine (record, history, Chart).
///
/// `ships` should hold one link per Ship; a Ship without a link holds every round.
/// Never panics on anything a Ship or the Cartographer sends, and returns once
/// the Chart reports an outcome or the round cap is reached.
pub fn run<C: Chart>(
    mut engine: Engine<C>,
    ships: Vec<ShipLink<C>>,
    cartographer: Option<CartographerLink<C>>,
) -> Engine<C> {
    let mut w = Wires {
        links: ships.into_iter().map(|l| (l.ship, l)).collect(),
        cart: cartographer,
        dead: BTreeSet::new(),
        control: Control {
            paused: false,
            step: false,
            deadline_ms: engine.chart().params().round_deadline_ms,
            next_mode: None,
        },
    };
    let mut mint = Mint::new();

    for (ship, msg) in engine.welcomes() {
        send_ship(&mut w, ship, msg);
    }

    while !engine.is_over() {
        poll_commands(&mut engine, &mut w);
        wait_while_paused(&mut engine, &mut w);
        if let Some(mode) = w.control.next_mode.take() {
            engine.set_mode(mode);
        }
        let order = engine.begin_round();
        let Some(round) = engine.round() else { break };
        info!(target: "admiralty", "round {round} begins ({:?})", engine.mode());
        // Old submissions (earlier rounds, duplicates) are thrown away unread.
        for link in w.links.values() {
            while link.from_ship.try_recv().is_ok() {}
        }
        let deadline_ms = w.control.deadline_ms;
        match engine.mode() {
            TurnMode::Simultaneous => {
                let mut expected = BTreeSet::new();
                for &ship in &order {
                    if let Some(msg) = engine.open_for(ship, deadline_ms, mint.next())
                        && send_ship(&mut w, ship, msg)
                    {
                        expected.insert(ship);
                    }
                }
                let mut got = collect(&mut engine, &mut w, expected, round, deadline_ms);
                for &ship in &order {
                    let out = engine.submit(ship, got.remove(&ship));
                    deliver(&mut w, out);
                }
            }
            TurnMode::Sequential => {
                for &ship in &order {
                    // `None`: sunk earlier this round, or the game is already over.
                    let Some(msg) = engine.open_for(ship, deadline_ms, mint.next()) else {
                        continue;
                    };
                    let mut got = BTreeMap::new();
                    if send_ship(&mut w, ship, msg) {
                        got = collect(&mut engine, &mut w, BTreeSet::from([ship]), round, deadline_ms);
                    }
                    let out = engine.submit(ship, got.remove(&ship));
                    deliver(&mut w, out);
                }
            }
        }
        let out = engine.finish_round();
        deliver(&mut w, out);
        if w.control.step {
            w.control.step = false;
            w.control.paused = true;
        }
    }
    info!(target: "admiralty", "game finished after {} rounds", engine.record().rounds.len());
    engine
}

/*Reads the commands already waiting, without blocking. Without this a Pause
sent between two rounds would only be seen while the next round collects.*/
fn poll_commands<C: Chart>(engine: &mut Engine<C>, w: &mut Wires<C>) {
    loop {
        let Some(link) = w.cart.as_ref() else { return };
        match link.from_cartographer.try_recv() {
            Ok(cmd) => command(engine, w, cmd, None),
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => {
                warn!(target: "admiralty", "cartographer disconnected: the game goes on");
                w.cart = None;
                return;
            }
        }
    }
}

/*While paused, the only thing to wait for is the Cartographer. If it goes
away, nobody can resume the game, so it resumes by itself.*/
fn wait_while_paused<C: Chart>(engine: &mut Engine<C>, w: &mut Wires<C>) {
    while w.control.paused {
        let Some(link) = w.cart.as_ref() else {
            w.control.paused = false;
            return;
        };
        if let Ok(cmd) = link.from_cartographer.recv() {
            command(engine, w, cmd, None);
        } else {
            warn!(target: "admiralty", "cartographer disconnected while paused: resuming");
            w.cart = None;
            w.control.paused = false;
        }
    }
}

/* Applies one Cartographer command. `expected` is the set of Ships being
waited for, when a round is collecting: `ExpireTurn` removes a Ship from it,
so that Ship holds. `Dump` answers at once with `try_send`, never blocking.*/
fn command<C: Chart>(
    engine: &mut Engine<C>,
    w: &mut Wires<C>,
    cmd: CartographerToAdmiralty,
    expected: Option<&mut BTreeSet<ShipId>>,
) {
    info!(target: "admiralty", "cartographer command: {cmd:?}");
    let control = &mut w.control;
    match cmd {
        CartographerToAdmiralty::Pause => control.paused = true,
        CartographerToAdmiralty::Resume => {
            control.paused = false;
            control.step = false;
        }
        CartographerToAdmiralty::Step => {
            control.paused = false;
            control.step = true;
        }
        CartographerToAdmiralty::SetMode { mode } => control.next_mode = Some(mode),
        CartographerToAdmiralty::SetDeadline { deadline_ms } => control.deadline_ms = deadline_ms,
        CartographerToAdmiralty::ExpireTurn { ship } => {
            if let Some(e) = expected {
                e.remove(&ship);
            }
        }
        CartographerToAdmiralty::Dump => {
            if let Some(link) = w.cart.as_ref()
                && link.to_cartographer.try_send(engine.dump()).is_err()
            {
                warn!(target: "admiralty", "dump dropped: cartographer channel full or closed");
            }
        }
        // Commands the WG may add later (the enum is `#[non_exhaustive]`).
        #[allow(unreachable_patterns)]
        _ => {}
    }
}

/*Waits for one submission from each expected Ship, until the deadline. One
`Select` covers the expected Ships and the Cartographer. At the deadline,
whatever is already in the channels still counts (WG #108). The result is a
map, so the caller submits in conflict order, not in arrival order.*/
fn collect<C: Chart>(
    engine: &mut Engine<C>,
    w: &mut Wires<C>,
    mut expected: BTreeSet<ShipId>,
    round: Round,
    deadline_ms: u32,
) -> BTreeMap<ShipId, ShipToAdmiralty> {
    let deadline = Instant::now() + Duration::from_millis(u64::from(deadline_ms));
    let mut got = BTreeMap::new();
    expected.retain(|s| !w.dead.contains(s) && w.links.contains_key(s));
    while !expected.is_empty() {
        let ships: Vec<ShipId> = expected.iter().copied().collect();
        let mut sel = Select::new();
        for s in &ships {
            if let Some(l) = w.links.get(s) {
                sel.recv(&l.from_ship);
            }
        }
        let cart_index = w.cart.as_ref().map(|c| sel.recv(&c.from_cartographer));
        let Ok(op) = sel.select_deadline(deadline) else {
            for s in ships {
                if let Some(l) = w.links.get(&s) {
                    while let Ok(msg) = l.from_ship.try_recv() {
                        if accept(s, msg, round, &mut got) {
                            break;
                        }
                    }
                }
            }
            break;
        };
        let index = op.index();
        let event = if Some(index) == cart_index {
            match w.cart.as_ref() {
                Some(c) => Event::Command(op.recv(&c.from_cartographer).ok()),
                None => break,
            }
        } else {
            let Some(&ship) = ships.get(index) else { break };
            let Some(l) = w.links.get(&ship) else { break };
            Event::Ship(ship, op.recv(&l.from_ship).ok())
        };
        drop(sel);
        match event {
            Event::Command(Some(cmd)) => command(engine, w, cmd, Some(&mut expected)),
            Event::Command(None) => {
                warn!(target: "admiralty", "cartographer disconnected: the game goes on");
                w.cart = None;
            }
            Event::Ship(ship, Some(msg)) => {
                if accept(ship, msg, round, &mut got) {
                    expected.remove(&ship);
                }
            }
            Event::Ship(ship, None) => {
                warn!(target: "admiralty", "round {round}: ship {} disconnected, it holds from now on", ship.0);
                w.dead.insert(ship);
                expected.remove(&ship);
            }
        }
    }
    got
}

/*Keeps the first submission for the open round and reports whether it did.
A submission for another round is ignored here, so it cannot take the place
of a later, correct one; the token is checked by the engine.*/
fn accept(ship: ShipId, msg: ShipToAdmiralty, round: Round, got: &mut BTreeMap<ShipId, ShipToAdmiralty>) -> bool {
    match &msg {
        ShipToAdmiralty::Submit { round: r, .. } if *r == round => {
            debug!(target: "admiralty", "round {round}: submission from ship {}", ship.0);
            got.insert(ship, msg);
            true
        }
        ShipToAdmiralty::Submit { round: r, .. } => {
            warn!(target: "admiralty", "round {round}: ship {} submitted for round {r}, discarded", ship.0);
            false
        }
        #[allow(unreachable_patterns)]
        _ => false,
    }
}

/*Sends to a Ship without blocking, and returns whether it was delivered.
Full channel: dropped, except `GameOver` (waits up to one deadline).
Disconnected: the Ship is marked dead (logged once). A Ship that only stopped
writing is still written to, so it can still get its `GameOver`.*/
fn send_ship<C: Chart>(w: &mut Wires<C>, ship: ShipId, msg: ToShip<C>) -> bool {
    let Some(link) = w.links.get(&ship) else {
        return false;
    };
    let game_over = matches!(msg, AdmiraltyToShip::GameOver { .. });
    match link.to_ship.try_send(msg) {
        Ok(()) => true,
        Err(TrySendError::Full(msg)) if game_over => {
            let wait = Duration::from_millis(u64::from(w.control.deadline_ms.max(1)));
            let ok = link.to_ship.send_timeout(msg, wait).is_ok();
            if !ok {
                warn!(target: "admiralty", "ship {}: GameOver could not be delivered", ship.0);
            }
            ok
        }
        Err(TrySendError::Full(_)) => {
            warn!(target: "admiralty", "ship {}: channel full, message dropped", ship.0);
            false
        }
        Err(TrySendError::Disconnected(_)) => {
            if w.dead.insert(ship) {
                warn!(target: "admiralty", "ship {} disconnected, it holds from now on", ship.0);
            }
            false
        }
    }
}

/*Delivers what the engine produced: to Ships through `send_ship`, to the
Cartographer with `try_send` (a full channel drops the state, a closed one
removes the Cartographer).*/
fn deliver<C: Chart>(w: &mut Wires<C>, out: Vec<Outgoing<C>>) {
    for o in out {
        match o {
            Outgoing::Ship(ship, msg) => {
                send_ship(w, ship, msg);
            }
            Outgoing::Cartographer(msg) => {
                let Some(c) = w.cart.as_ref() else { continue };
                match c.to_cartographer.try_send(msg) {
                    Ok(()) => {}
                    Err(TrySendError::Full(_)) => {
                        warn!(target: "admiralty", "cartographer channel full: state dropped");
                    }
                    Err(TrySendError::Disconnected(_)) => {
                        warn!(target: "admiralty", "cartographer disconnected: the game goes on");
                        w.cart = None;
                    }
                }
            }
        }
    }
}
