//! A small fake Chart and scripted Ships for the Admiralty's tests.
//!
//! This file must stay in `tests/fake/mod.rs`: every `.rs` directly inside
//! `tests/` is compiled as a test crate of its own.
//!
//! Rules of the fake: Ship `i` starts at `(10·i, 0)` with 2 hull points; a
//! move must go to a free neighbour; a bombard deals 1 damage at any range;
//! the Treasure is at Ship 0's start, so `Declare` by Ship 0 (if it has not
//! moved) wins; the game also ends at the round cap or when nobody is afloat.

#![allow(dead_code, clippy::missing_panics_doc, clippy::unused_self)]

use std::collections::{BTreeMap, BTreeSet};

use std::time::Duration;

use admiralty::ShipMain;
use admiralty::protocol::{
    Action, AdmiraltyRejections, AdmiraltyToShip, Chart, EndReason, Report, ShipToAdmiralty, ToShip,
};
use common::geometry::{Cell, DefaultMap, Terrain};
use common::shared::{Params, Round, Seed, ShipId, TurnToken};
use crossbeam_channel::Sender;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FakeEvent {
    Held(ShipId),
    Moved(ShipId, Cell),
    Fired { by: ShipId, target: ShipId },
    Sunk(ShipId),
    Declared(ShipId),
    RoundEnded(Round),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FakeRejection {
    WrongRound(Round),
    StaleToken,
    TooMuchMail,
    NotANeighbour,
    CellOccupied,
    NoSuchShip,
    Unsupported,
}

impl AdmiraltyRejections for FakeRejection {
    fn wrong_round(open: Round) -> Self {
        Self::WrongRound(open)
    }
    fn stale_token() -> Self {
        Self::StaleToken
    }
    fn too_much_mail() -> Self {
        Self::TooMuchMail
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FakeView {
    pub me: ShipId,
    pub at: Cell,
    pub round: Round,
}

#[derive(Debug)]
pub struct Valid(ShipId, Action);

#[derive(Debug, Clone)]
pub struct FakeChart {
    pub params: Params,
    pub seed: Seed,
    pub round: Round,
    pub pos: BTreeMap<ShipId, Cell>,
    pub hull: BTreeMap<ShipId, u32>,
    pub declared: bool,
    /// Every applied action: (round, ship, action), in order.
    pub log: Vec<(Round, ShipId, Action)>,
    pub advances: u32,
    map: DefaultMap,
}

pub const TREASURE: Cell = Cell { q: 0, r: 0 };

impl FakeChart {
    fn afloat(&self) -> BTreeSet<ShipId> {
        self.pos.keys().copied().collect()
    }
    fn to_all(&self, event: FakeEvent) -> Report<FakeEvent> {
        Report {
            to: ShipId::ALL.into_iter().collect(),
            event,
        }
    }
}

impl Chart for FakeChart {
    type ValidatedAction = Valid;
    type Event = FakeEvent;
    type ShipView = FakeView;
    type SpectatorView = BTreeMap<ShipId, Cell>;
    type Outcome = String;
    type Rejection = FakeRejection;
    type GenError = String;
    type Map = DefaultMap;

    fn generate(seed: Seed, params: &Params) -> Result<Self, String> {
        if params.round_cap == 0 {
            return Err("round_cap must be positive".into());
        }
        let pos = ShipId::ALL
            .into_iter()
            .map(|s| {
                (
                    s,
                    Cell {
                        q: 10 * i32::from(s.0),
                        r: 0,
                    },
                )
            })
            .collect();
        let hull = ShipId::ALL.into_iter().map(|s| (s, 2)).collect();
        let map = DefaultMap::try_new(1, Cell { q: 0, r: 0 }.disc(1).map(|c| (c, Terrain::Clear)))
            .map_err(|e| format!("{e}"))?;
        Ok(Self {
            params: *params,
            seed,
            round: 1,
            pos,
            hull,
            declared: false,
            log: Vec::new(),
            advances: 0,
            map,
        })
    }

    fn validate(&self, ship: ShipId, action: &Action) -> Result<Valid, FakeRejection> {
        let Some(&at) = self.pos.get(&ship) else {
            return Err(FakeRejection::NoSuchShip);
        };
        match *action {
            Action::Hold | Action::Declare => Ok(Valid(ship, *action)),
            Action::Move { to } => {
                if at.neighbours().contains(&to) {
                    if self.pos.values().any(|&c| c == to) {
                        Err(FakeRejection::CellOccupied)
                    } else {
                        Ok(Valid(ship, *action))
                    }
                } else {
                    Err(FakeRejection::NotANeighbour)
                }
            }
            Action::Bombard { target } => {
                if target != ship && self.pos.contains_key(&target) {
                    Ok(Valid(ship, *action))
                } else {
                    Err(FakeRejection::NoSuchShip)
                }
            }
            _ => Err(FakeRejection::Unsupported),
        }
    }

    fn apply(&mut self, Valid(ship, action): Valid) -> Vec<Report<FakeEvent>> {
        self.log.push((self.round, ship, action));
        match action {
            Action::Move { to } => {
                self.pos.insert(ship, to);
                vec![self.to_all(FakeEvent::Moved(ship, to))]
            }
            Action::Bombard { target } => {
                let mut out = vec![Report {
                    to: BTreeSet::from([ship, target]),
                    event: FakeEvent::Fired { by: ship, target },
                }];
                let left = self.hull.get(&target).copied().unwrap_or(0).saturating_sub(1);
                self.hull.insert(target, left);
                if left == 0 {
                    self.pos.remove(&target);
                    out.push(self.to_all(FakeEvent::Sunk(target)));
                }
                out
            }
            Action::Declare => {
                if self.pos.get(&ship) == Some(&TREASURE) {
                    self.declared = true;
                }
                vec![self.to_all(FakeEvent::Declared(ship))]
            }
            _ => vec![Report {
                to: BTreeSet::from([ship]),
                event: FakeEvent::Held(ship),
            }],
        }
    }

    fn advance_round(&mut self) -> Vec<Report<FakeEvent>> {
        self.round += 1;
        self.advances += 1;
        vec![Report {
            to: self.afloat(),
            event: FakeEvent::RoundEnded(self.round),
        }]
    }

    fn view_for(&self, ship: ShipId) -> Option<FakeView> {
        self.pos.get(&ship).map(|&at| FakeView {
            me: ship,
            at,
            round: self.round,
        })
    }

    fn spectator_view(&self) -> BTreeMap<ShipId, Cell> {
        self.pos.clone()
    }

    fn outcome(&self) -> Option<String> {
        if self.declared {
            Some("declared".into())
        } else if self.round > self.params.round_cap {
            Some("cap".into())
        } else if self.pos.is_empty() {
            Some("nobody afloat".into())
        } else {
            None
        }
    }

    fn params(&self) -> Params {
        self.params
    }
    fn map(&self) -> &DefaultMap {
        &self.map
    }
    fn weather_seed(&self) -> Seed {
        self.seed ^ 0x5EA
    }
    fn round(&self) -> Round {
        self.round
    }
}

pub type Msg = ToShip<FakeChart>;

pub fn params(round_cap: Round, deadline_ms: u32) -> Params {
    Params::default()
        .with_round_cap(round_cap)
        .with_round_deadline_ms(deadline_ms)
}

// ---------------------------------------------------------------------------
// Scripted Ships for the transport tests (part 4). Each one runs in its own
// thread, started by `play`, and reports what it sees on a `Sender` that the
// test reads afterwards.

/// What a scripted Ship saw, reported to the test thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Seen {
    Welcome,
    Open(Round),
    Result(Round),
    Rejected(Round, FakeRejection),
    Over(Round, EndReason),
    /// Any message that arrived after `GameOver` (must never happen).
    AfterOver,
}

/// The channel a scripted Ship reports on.
pub type Log = Sender<(ShipId, Seen)>;

fn seen(msg: &Msg) -> Option<Seen> {
    Some(match msg {
        AdmiraltyToShip::Welcome(_) => Seen::Welcome,
        AdmiraltyToShip::RoundOpen { round, .. } => Seen::Open(*round),
        AdmiraltyToShip::RoundResult { round, .. } => Seen::Result(*round),
        AdmiraltyToShip::Rejected { round, reason } => Seen::Rejected(*round, reason.clone()),
        AdmiraltyToShip::GameOver { round, reason, .. } => Seen::Over(*round, *reason),
        _ => return None,
    })
}

/// A Ship that answers every `RoundOpen` with `decide(me, round)` after `delay`
/// (`None`: no answer). It reads until the Admiralty closes its channel.
pub fn scripted(
    log: Log,
    delay: Duration,
    decide: impl Fn(ShipId, Round) -> Option<(Round, Action)> + Send + 'static,
) -> ShipMain<FakeChart> {
    Box::new(move |me, rx, tx| {
        let mut over = false;
        while let Ok(msg) = rx.recv() {
            if let Some(s) = seen(&msg) {
                let _ = log.send((me, if over { Seen::AfterOver } else { s }));
            }
            match msg {
                AdmiraltyToShip::RoundOpen { round, token, .. } => {
                    if let Some((r, action)) = decide(me, round) {
                        std::thread::sleep(delay);
                        let _ = tx.send(ShipToAdmiralty::Submit {
                            round: r,
                            token,
                            action,
                            outbox: Vec::new(),
                        });
                    }
                }
                AdmiraltyToShip::GameOver { .. } => over = true,
                _ => {}
            }
        }
    })
}

/// Always answers `Hold`, at once.
pub fn holder(log: Log) -> ShipMain<FakeChart> {
    scripted(log, Duration::ZERO, |_, r| Some((r, Action::Hold)))
}

/// Never answers, but reads everything.
pub fn silent(log: Log) -> ShipMain<FakeChart> {
    scripted(log, Duration::ZERO, |_, _| None)
}

/// Answers `Declare`, always naming the next round.
pub fn wrong_round(log: Log) -> ShipMain<FakeChart> {
    scripted(log, Duration::ZERO, |_, r| Some((r + 1, Action::Declare)))
}

/// Answers `Hold` for three rounds, then never again.
pub fn quitter(log: Log) -> ShipMain<FakeChart> {
    scripted(log, Duration::ZERO, |_, r| (r <= 3).then_some((r, Action::Hold)))
}

/// Reads two messages, then panics (its endpoints are dropped).
pub fn panicker() -> ShipMain<FakeChart> {
    Box::new(|_, rx, _tx| {
        let _ = rx.recv();
        let _ = rx.recv();
        panic!("this ship panics on purpose");
    })
}

/// Returns at once, dropping both endpoints before the game starts.
pub fn vanished() -> ShipMain<FakeChart> {
    Box::new(|_, _rx, _tx| {})
}

/// Every round: one real `Hold`, then 100 submissions with wrong rounds and
/// fake tokens, all `Declare`. Never reads results.
pub fn flooder() -> ShipMain<FakeChart> {
    Box::new(|_, rx, tx| {
        while let Ok(msg) = rx.recv() {
            if let AdmiraltyToShip::RoundOpen { round, token, .. } = msg {
                let _ = tx.try_send(ShipToAdmiralty::Submit {
                    round,
                    token,
                    action: Action::Hold,
                    outbox: Vec::new(),
                });
                for k in 1..=100u32 {
                    let _ = tx.try_send(ShipToAdmiralty::Submit {
                        round: round.wrapping_add(k),
                        token: TurnToken::new(u64::from(k)),
                        action: Action::Declare,
                        outbox: Vec::new(),
                    });
                }
            }
        }
    })
}

/// Answers with a guessed token (nonce 1, 2, 3...) and `Declare`.
pub fn forger(log: Log) -> ShipMain<FakeChart> {
    Box::new(move |me, rx, tx| {
        let mut guess = 0u64;
        while let Ok(msg) = rx.recv() {
            if let Some(s) = seen(&msg) {
                let _ = log.send((me, s));
            }
            if let AdmiraltyToShip::RoundOpen { round, .. } = msg {
                guess += 1;
                let _ = tx.try_send(ShipToAdmiralty::Submit {
                    round,
                    token: TurnToken::new(guess),
                    action: Action::Declare,
                    outbox: Vec::new(),
                });
            }
        }
    })
}

/// Never reads anything: its inbound channel fills up. Keeps its endpoints for `for_ms`.
pub fn deaf(for_ms: u64) -> ShipMain<FakeChart> {
    Box::new(move |_, rx, tx| {
        std::thread::sleep(Duration::from_millis(for_ms));
        drop((rx, tx));
    })
}
