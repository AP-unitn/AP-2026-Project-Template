//! The round engine: every rule of the Admiralty, with no threads and no clock.
//!
//! The transport (part 4) only moves messages and measures deadlines; every
//! decision goes through these calls, so the engine is tested deterministically
//! against a fake Chart.
//!
//! A round, in both modes:
//! 1. [`Engine::begin_round`] fixes the conflict order;
//! 2. [`Engine::open_for`] issues a `RoundOpen` with a fresh token
//!    (Simultaneous: every Ship; Sequential: one at a time, in order);
//! 3. [`Engine::submit`] checks one submission and applies it at once;
//!    a missing, late or refused submission is `Hold`;
//! 4. [`Engine::finish_round`] calls `advance_round` and builds results,
//!    letters, `GameOver`s and the Cartographer's state.

use std::collections::{BTreeMap, BTreeSet};

use common::shared::{Params, Round, Seed, ShipId, TurnToken};
use log::{debug, info, warn};

use crate::conflict_order::{base_order, round_order};
use crate::protocol::{
    Action, AdmiraltyRejections, AdmiraltyToCartographer, AdmiraltyToShip, Chart, Delivered, EndReason, Letter, Report,
    ShipToAdmiralty, ToCartographer, ToShip, TurnMode, Welcome, mail_within_limits,
};
use crate::record::{Applied, GameRecord, RoundRecord};

/// A message produced by the engine, for the transport to deliver.
#[derive(Debug)]
pub enum Outgoing<C: Chart> {
    /// To one Ship.
    Ship(ShipId, ToShip<C>),
    /// To the Cartographer, if there is one.
    Cartographer(ToCartographer<C>),
}

/*Everything about the round being played. It exists only between
`begin_round` and `finish_round`, so nothing leaks into the next round.
- `tokens`: the token issued to each Ship, to check its answer;
- `done`: Ships whose turn is over (applied or skipped), so a second
submission is ignored;
`events`: what each Ship may know; `all_events`: everything, for the
Cartographer;
`letters`: accepted letters with their real sender, delivered at the end.*/

#[derive(Debug)]
struct RoundState<E> {
    round: Round,
    order: Vec<ShipId>,
    tokens: BTreeMap<ShipId, TurnToken>,
    done: BTreeSet<ShipId>,
    events: BTreeMap<ShipId, Vec<E>>,
    all_events: Vec<E>,
    letters: Vec<(ShipId, Letter)>,
    record: RoundRecord,
}

/*The state of one game.
`base`: the conflict order computed once from the seed (part 2);
`told`: Ships that already got their single `GameOver`;
`over`: set as soon as the Chart reports an outcome;
`record`: what `replay` needs; `history`: every report, to compare replays.*/
/// The Admiralty's rules for one game.
#[derive(Debug)]
pub struct Engine<C: Chart> {
    chart: C,
    base: [u8; 6],
    mode: TurnMode,
    told: BTreeSet<ShipId>,
    over: bool,
    current: Option<RoundState<C::Event>>,
    record: GameRecord,
    history: Vec<Vec<Report<C::Event>>>,
}

impl<C: Chart> Engine<C> {
    /*Construction. `start` generates the world; `with_chart` takes one already
    made (used by tests). The seed is stored only in the record, never logged.*/
    /// Generates the world from `seed` and prepares a game in `mode`.
    ///
    /// # Errors
    /// The Chart's generation error.
    pub fn start(seed: Seed, params: &Params, mode: TurnMode) -> Result<Self, C::GenError> {
        let chart = C::generate(seed, params)?;
        Ok(Self::with_chart(chart, seed, mode))
    }

    /// Wraps a Chart already generated from `seed`.
    #[must_use]
    pub fn with_chart(chart: C, seed: Seed, mode: TurnMode) -> Self {
        let params = chart.params();
        Self {
            chart,
            base: base_order(seed),
            mode,
            told: BTreeSet::new(),
            over: false,
            current: None,
            record: GameRecord::new(seed, params),
            history: Vec::new(),
        }
    }

    /*Read-only accessors and the mode switch. A new mode only takes effect at
    the next `begin_round`, because the round state copies it there.*/
    /// The Chart, read-only.
    #[must_use]
    pub fn chart(&self) -> &C {
        &self.chart
    }

    /// The current mode.
    #[must_use]
    pub fn mode(&self) -> TurnMode {
        self.mode
    }

    /// Changes the mode from the next round.
    pub fn set_mode(&mut self, mode: TurnMode) {
        self.mode = mode;
    }

    /// `true` once the game has ended.
    #[must_use]
    pub fn is_over(&self) -> bool {
        self.over
    }

    /// Ships still in the game: afloat and not yet told `GameOver`.
    #[must_use]
    pub fn afloat(&self) -> Vec<ShipId> {
        ShipId::ALL
            .into_iter()
            .filter(|s| !self.told.contains(s) && self.chart.view_for(*s).is_some())
            .collect()
    }

    /*One `Welcome` per Ship: its id, the roster, params, map and the wind
    seed. Never the game seed: with it a Ship could regenerate the world.*/
    /// The `Welcome` for every Ship.
    #[must_use]
    pub fn welcomes(&self) -> Vec<(ShipId, ToShip<C>)> {
        ShipId::ALL
            .into_iter()
            .map(|ship| {
                (
                    ship,
                    AdmiraltyToShip::Welcome(Welcome {
                        ship,
                        roster: ShipId::ALL.to_vec(),
                        params: self.chart.params(),
                        map: self.chart.map().clone(),
                        weather_seed: self.chart.weather_seed(),
                    }),
                )
            })
            .collect()
    }

    /*Uses `round_order` (part 2) with the Ships afloat now, converts the `u8`
    ids to `ShipId` and opens a fresh round state. Also starts a new entry in
    `history`, so reports are grouped by round as `replay` returns them.*/
    /// Starts a round and returns its conflict order (Ships afloat only).
    /// Empty once the game is over.
    pub fn begin_round(&mut self) -> Vec<ShipId> {
        if self.over {
            return Vec::new();
        }
        let round = self.chart.round();
        let afloat: BTreeSet<ShipId> = self.afloat().into_iter().collect();
        let order: Vec<ShipId> = round_order(self.base, round, |s| afloat.contains(&ShipId(s)))
            .map(ShipId)
            .collect();
        info!(target: "admiralty", "round {round} begins, mode {:?}, order {order:?}", self.mode);
        self.history.push(Vec::new());
        self.current = Some(RoundState {
            round,
            order: order.clone(),
            tokens: BTreeMap::new(),
            done: BTreeSet::new(),
            events: BTreeMap::new(),
            all_events: Vec::new(),
            letters: Vec::new(),
            record: RoundRecord {
                round,
                mode: self.mode,
                applied: Vec::new(),
                letters: Vec::new(),
            },
        });
        order
    }

    /// The round being played, if any.
    #[must_use]
    pub fn round(&self) -> Option<Round> {
        self.current.as_ref().map(|r| r.round)
    }

    /*Builds the `RoundOpen` and remembers the token. `TurnToken` is not
    `Clone`, so two equal tokens are made from the same nonce: one kept, one
    sent. Refused for a sunk Ship, a Ship not in the order, or one already done.*/
    /// `RoundOpen` for `ship`, with a token made from `nonce` (the transport
    /// draws it so the Ships cannot guess it). `None` if `ship` is not in this round.
    pub fn open_for(&mut self, ship: ShipId, deadline_ms: u32, nonce: u64) -> Option<ToShip<C>> {
        let view = self.chart.view_for(ship)?;
        let state = self.current.as_mut()?;
        if self.over || !state.order.contains(&ship) || state.done.contains(&ship) {
            return None;
        }
        state.tokens.insert(ship, TurnToken::new(nonce));
        Some(AdmiraltyToShip::RoundOpen {
            round: state.round,
            deadline_ms,
            view,
            token: TurnToken::new(nonce),
        })
    }

    /*The Admiralty's own checks, in this order:
    1. ignore it if there is no round, the game is over, the Ship is not in
    the order or its turn is already done (`done.insert` fails);
    2. skip it if the Ship sank earlier in this round;
    3. wrong round: discarded with no answer (Protocol §7.3), `Hold`;
    4. wrong token: `Rejected(stale_token)`, `Hold`;
    5. too much mail: `Rejected(too_much_mail)`, `Hold`, and the letters go too;
    6. otherwise the letters are kept and the action goes to the Chart.
    `None` (silence or timeout) and any future message kind are `Hold`.*/
    /// Checks and applies `ship`'s submission (`None` = no answer: `Hold`).
    ///
    /// Never panics, whatever the submission contains. Ignored if the game is
    /// over, the Ship is not in the round, or its turn is already done.
    pub fn submit(&mut self, ship: ShipId, submission: Option<ShipToAdmiralty>) -> Vec<Outgoing<C>> {
        let mut out = Vec::new();
        let Some(state) = self.current.as_mut() else {
            return out;
        };
        if self.over || !state.order.contains(&ship) || !state.done.insert(ship) {
            return out;
        }
        let round = state.round;
        if self.told.contains(&ship) || self.chart.view_for(ship).is_none() {
            return out;
        }
        let action = match submission {
            Some(ShipToAdmiralty::Submit {
                round: r,
                token,
                action,
                outbox,
            }) => {
                if r != round {
                    warn!(target: "admiralty", "round {round}: ship {} answered round {r}, discarded", ship.0);
                    Action::Hold
                } else if state.tokens.get(&ship) != Some(&token) {
                    warn!(target: "admiralty", "round {round}: ship {} sent a stale token", ship.0);
                    out.push(Outgoing::Ship(
                        ship,
                        AdmiraltyToShip::Rejected {
                            round,
                            reason: C::Rejection::stale_token(),
                        },
                    ));
                    Action::Hold
                } else if !mail_within_limits(&outbox) {
                    warn!(target: "admiralty", "round {round}: ship {} sent too much mail ({} letters)", ship.0, outbox.len());
                    out.push(Outgoing::Ship(
                        ship,
                        AdmiraltyToShip::Rejected {
                            round,
                            reason: C::Rejection::too_much_mail(),
                        },
                    ));
                    Action::Hold
                } else {
                    for letter in outbox {
                        debug!(target: "admiralty", "round {round}: letter from {} to {}", ship.0, letter.to.0);
                        state.letters.push((ship, letter.clone()));
                        state.record.letters.push((ship, letter));
                    }
                    action
                }
            }
            #[allow(unreachable_patterns)]
            None | Some(_) => Action::Hold,
        };
        out.extend(self.apply(ship, action));
        out
    }

    /*`validate` then, immediately, `apply`: nothing can change the Chart in
    between. If the Chart refuses, the Ship gets `Rejected` with the Chart's
    reason and plays `Hold` instead. Only what is really applied goes into the
    record, so `replay` repeats exactly the same calls. After each action:
    new sinkings get their `GameOver`, and an outcome stops the round.*/
    fn apply(&mut self, ship: ShipId, action: Action) -> Vec<Outgoing<C>> {
        let mut out = Vec::new();
        let Some(round) = self.round() else {
            return out;
        };
        let (played, validated) = match self.chart.validate(ship, &action) {
            Ok(v) => (action, Some(v)),
            Err(reason) => {
                info!(target: "admiralty", "round {round}: ship {} {action:?} rejected: {reason:?}", ship.0);
                out.push(Outgoing::Ship(ship, AdmiraltyToShip::Rejected { round, reason }));
                (Action::Hold, self.chart.validate(ship, &Action::Hold).ok())
            }
        };
        if let Some(v) = validated {
            let reports = self.chart.apply(v);
            debug!(target: "admiralty", "round {round}: ship {} {played:?} applied, {} reports", ship.0, reports.len());
            if let Some(state) = self.current.as_mut() {
                state.record.applied.push(Applied { ship, action: played });
            }
            self.dispatch(reports);
        }
        out.extend(self.sinkings());
        if self.chart.outcome().is_some() {
            self.over = true;
        }
        out
    }

    /*Each report goes to the event list of each of its recipients (the Chart
    decides who may know what), to the Cartographer's list and to `history`.*/
    fn dispatch(&mut self, reports: Vec<Report<C::Event>>) {
        if let Some(state) = self.current.as_mut() {
            for report in &reports {
                for ship in &report.to {
                    state.events.entry(*ship).or_default().push(report.event.clone());
                }
                state.all_events.push(report.event.clone());
            }
        }
        if let Some(last) = self.history.last_mut() {
            last.extend(reports);
        }
    }

    /*A Ship has sunk when the Chart no longer gives it a view. Each one gets a
    single `GameOver { Sunk }`, right away; `told` makes sure it is the last
    message it ever receives.*/
    fn sinkings(&mut self) -> Vec<Outgoing<C>> {
        let round = self.round().unwrap_or_else(|| self.chart.round());
        let sunk: Vec<ShipId> = ShipId::ALL
            .into_iter()
            .filter(|s| !self.told.contains(s) && self.chart.view_for(*s).is_none())
            .collect();
        sunk.into_iter()
            .map(|ship| {
                self.told.insert(ship);
                info!(target: "admiralty", "round {round}: ship {} sunk", ship.0);
                Outgoing::Ship(
                    ship,
                    AdmiraltyToShip::GameOver {
                        round,
                        reason: EndReason::Sunk,
                        outcome: None,
                    },
                )
            })
            .collect()
    }

    /*End of round, in this order:
    1. `advance_round`, unless a declaration already ended the game;
    2. why the game ends, if it does: declaration, round cap (checked here
    too, in case a Chart forgets), or any other outcome of the Chart;
    3. letters: stamped with the real sender, only to Ships still afloat,
    never to oneself; the others are dropped;
    4. one `RoundResult` per Ship afloat, then the Cartographer's state;
    5. if the game ended, one `GameOver` per Ship afloat, after its result.*/
    /// Ends the round: `advance_round`, results, letters, `GameOver`s, Cartographer state.
    ///
    /// Sunk Ships get no `RoundResult` (they already had their `GameOver`).
    /// Does nothing if no round is open.
    pub fn finish_round(&mut self) -> Vec<Outgoing<C>> {
        let mut out = Vec::new();
        if self.current.is_none() {
            return out;
        }
        let declared = self.over;
        if !declared {
            let reports = self.chart.advance_round();
            self.dispatch(reports);
            out.extend(self.sinkings());
        }
        let Some(state) = self.current.take() else {
            return out;
        };
        let round = state.round;
        let outcome = self.chart.outcome();
        let capped = round >= self.chart.params().round_cap;
        let reason = if declared {
            Some(EndReason::Declared)
        } else if capped {
            Some(EndReason::RoundCap)
        } else if outcome.is_some() {
            Some(EndReason::Declared)
        } else {
            None
        };

        let afloat: BTreeSet<ShipId> = self.afloat().into_iter().collect();
        let mut inbox: BTreeMap<ShipId, Vec<Delivered>> = BTreeMap::new();
        for (from, letter) in state.letters {
            if letter.to != from && afloat.contains(&letter.to) {
                inbox.entry(letter.to).or_default().push(Delivered {
                    round,
                    clues: letter.clues,
                    text: letter.text,
                    from,
                });
            } else {
                debug!(target: "admiralty", "round {round}: letter from {} to {} dropped", from.0, letter.to.0);
            }
        }
        let mut events = state.events;
        for &ship in &afloat {
            if let Some(view) = self.chart.view_for(ship) {
                out.push(Outgoing::Ship(
                    ship,
                    AdmiraltyToShip::RoundResult {
                        round,
                        view,
                        events: events.remove(&ship).unwrap_or_default(),
                        inbox: inbox.remove(&ship).unwrap_or_default(),
                    },
                ));
            }
        }
        out.push(Outgoing::Cartographer(AdmiraltyToCartographer::State {
            round,
            state: self.chart.spectator_view(),
            events: state.all_events,
            mode: self.mode,
        }));
        if let Some(reason) = reason {
            info!(target: "admiralty", "round {round}: game over, {reason:?}");
            self.over = true;
            for ship in afloat {
                self.told.insert(ship);
                out.push(Outgoing::Ship(
                    ship,
                    AdmiraltyToShip::GameOver {
                        round,
                        reason,
                        outcome: outcome.clone(),
                    },
                ));
            }
        }
        self.record.rounds.push(state.record);
        out
    }

    // For the Cartographer's `Dump`: the state now, with the events of the
    // round in progress (none between rounds).
    /// The full state now, for `Dump`.
    #[must_use]
    pub fn dump(&self) -> ToCartographer<C> {
        AdmiraltyToCartographer::State {
            round: self.chart.round(),
            state: self.chart.spectator_view(),
            events: self.current.as_ref().map(|s| s.all_events.clone()).unwrap_or_default(),
            mode: self.mode,
        }
    }

    /// The record so far (seed, params, modes, every applied action and letter).
    #[must_use]
    pub fn record(&self) -> &GameRecord {
        &self.record
    }

    /// Every report produced, grouped by round, to compare with [`crate::record::replay`].
    #[must_use]
    pub fn history(&self) -> &[Vec<Report<C::Event>>] {
        &self.history
    }
}
