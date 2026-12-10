//! The Admiralty with real threads and channels: hostile and broken Ships,
//! deadlines, both modes over 200 rounds, the Cartographer's commands.

#![allow(clippy::too_many_lines)]

mod fake;

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use admiralty::conflict_order::{base_order, round_order};
use admiralty::protocol::{Action, AdmiraltyToCartographer, CartographerToAdmiralty, EndReason, TurnMode};
use admiralty::record::replay;
use admiralty::{ShipMain, cartographer_channels, play};
use common::shared::ShipId;
use crossbeam_channel::{Receiver, unbounded};
use fake::{
    FakeChart, FakeRejection, Seen, deaf, flooder, forger, holder, panicker, params, quitter, scripted, silent,
    vanished, wrong_round,
};

type Seen6 = BTreeMap<ShipId, Vec<Seen>>;

/// Waits a moment for the Ship threads to report, then groups what each saw.
fn seen(log: &Receiver<(ShipId, Seen)>) -> Seen6 {
    std::thread::sleep(Duration::from_millis(100));
    let mut m: Seen6 = BTreeMap::new();
    while let Ok((s, x)) = log.try_recv() {
        m.entry(s).or_default().push(x);
    }
    m
}

/// The `GameOver` reasons a Ship received.
fn overs(v: &[Seen]) -> Vec<EndReason> {
    v.iter()
        .filter_map(|x| if let Seen::Over(_, r) = x { Some(*r) } else { None })
        .collect()
}

/// Every action applied for `ship`.
fn applied(chart: &FakeChart, ship: ShipId) -> Vec<Action> {
    chart.log.iter().filter(|l| l.1 == ship).map(|l| l.2).collect()
}

// --- Deadlines ------------------------------------------------------------

#[test]
fn silent_ships_hold_and_the_game_ends_on_time() {
    let (tx, rx) = unbounded();
    let ships: Vec<ShipMain<FakeChart>> = (0..6).map(|_| silent(tx.clone())).collect();
    let start = Instant::now();
    let e = play::<FakeChart>(1, &params(10, 20), TurnMode::Simultaneous, ships, None).unwrap();
    assert!(start.elapsed() < Duration::from_secs(3), "took {:?}", start.elapsed());
    assert_eq!(e.record().rounds.len(), 10);
    assert!(e.chart().log.iter().all(|l| l.2 == Action::Hold));
    let m = seen(&rx);
    for s in ShipId::ALL {
        let v = &m[&s];
        assert_eq!(v[0], Seen::Welcome, "Welcome comes first");
        assert_eq!(v.iter().filter(|x| **x == Seen::Open(1)).count(), 1);
        assert_eq!(overs(v), vec![EndReason::RoundCap]);
        assert!(matches!(v.last(), Some(Seen::Over(..))), "GameOver is the last message");
        assert!(!v.contains(&Seen::AfterOver));
    }
}

#[test]
fn a_simultaneous_round_lasts_one_deadline_not_six() {
    let (tx, _rx) = unbounded();
    let ships: Vec<ShipMain<FakeChart>> = (0..6).map(|_| silent(tx.clone())).collect();
    let start = Instant::now();
    play::<FakeChart>(2, &params(3, 150), TurnMode::Simultaneous, ships, None).unwrap();
    let took = start.elapsed();
    // 3 rounds × 150 ms; six deadlines per round would be 2.7 s.
    assert!(took >= Duration::from_millis(450), "rounds ended early: {took:?}");
    assert!(took < Duration::from_millis(1500), "waited once per Ship: {took:?}");
}

#[test]
fn deadline_takes_on_time_answers_and_holds_late_ones() {
    let (tx, rx) = unbounded();
    let late = scripted(tx.clone(), Duration::from_millis(400), |_, r| {
        Some((r, Action::Declare))
    });
    let quick = scripted(tx.clone(), Duration::from_millis(5), |_, r| Some((r, Action::Declare)));
    let mut ships: Vec<ShipMain<FakeChart>> = vec![late, quick];
    for _ in 2..6 {
        ships.push(holder(tx.clone()));
    }
    let e = play::<FakeChart>(4, &params(2, 100), TurnMode::Simultaneous, ships, None).unwrap();
    let r1: Vec<_> = e.chart().log.iter().filter(|l| l.0 == 1).collect();
    assert!(
        r1.iter().any(|l| l.1 == ShipId(1) && l.2 == Action::Declare),
        "on-time answer applied"
    );
    assert!(
        r1.iter().any(|l| l.1 == ShipId(0) && l.2 == Action::Hold),
        "late answer is Hold"
    );
    drop(seen(&rx));
}

// --- Hostile and broken Ships ---------------------------------------------

#[test]
fn hostile_and_broken_ships_cannot_stop_the_game() {
    for mode in [TurnMode::Simultaneous, TurnMode::Sequential] {
        let (tx, rx) = unbounded();
        let ships: Vec<ShipMain<FakeChart>> = vec![
            holder(tx.clone()),
            panicker(),
            wrong_round(tx.clone()),
            flooder(),
            quitter(tx.clone()),
            deaf(2_000),
        ];
        let start = Instant::now();
        let e = play::<FakeChart>(3, &params(30, 15), mode, ships, None).unwrap();
        assert!(
            start.elapsed() < Duration::from_secs(15),
            "{mode:?}: took {:?}",
            start.elapsed()
        );
        assert_eq!(e.record().rounds.len(), 30, "{mode:?}");
        let m = seen(&rx);
        for s in [0, 2, 4].map(ShipId) {
            assert_eq!(overs(&m[&s]), vec![EndReason::RoundCap], "{mode:?}, ship {}", s.0);
            assert!(!m[&s].contains(&Seen::AfterOver));
        }
        // Wrong rounds are discarded without an answer (Protocol §7.3) and played as Hold.
        assert!(!m[&ShipId(2)].iter().any(|x| matches!(x, Seen::Rejected(..))));
        assert!(applied(e.chart(), ShipId(2)).iter().all(|a| *a == Action::Hold));
        // The flooder's fake Declares (wrong rounds, fake tokens) never count.
        assert!(applied(e.chart(), ShipId(3)).iter().all(|a| *a == Action::Hold));
        assert!(!e.chart().declared);
        // Every Ship, even the panicked and the deaf one, has one action per round.
        for s in ShipId::ALL {
            assert_eq!(applied(e.chart(), s).len(), 30, "{mode:?}, ship {}", s.0);
        }
    }
}

#[test]
fn guessed_tokens_are_rejected_and_vanished_ships_hold() {
    for mode in [TurnMode::Simultaneous, TurnMode::Sequential] {
        let (tx, rx) = unbounded();
        let ships: Vec<ShipMain<FakeChart>> = vec![
            forger(tx.clone()),
            vanished(),
            holder(tx.clone()),
            holder(tx.clone()),
            holder(tx.clone()),
            holder(tx.clone()),
        ];
        let e = play::<FakeChart>(11, &params(5, 50), mode, ships, None).unwrap();
        assert_eq!(e.record().rounds.len(), 5);
        assert!(applied(e.chart(), ShipId(0)).iter().all(|a| *a == Action::Hold));
        assert!(applied(e.chart(), ShipId(1)).iter().all(|a| *a == Action::Hold));
        let m = seen(&rx);
        let stale = m[&ShipId(0)]
            .iter()
            .filter(|x| matches!(x, Seen::Rejected(_, FakeRejection::StaleToken)))
            .count();
        assert_eq!(stale, 5, "{mode:?}: one Rejected(stale_token) per round");
    }
}

// --- Order, modes and replay ----------------------------------------------

#[test]
fn two_hundred_rounds_both_modes_and_identical_replay() {
    for mode in [TurnMode::Simultaneous, TurnMode::Sequential] {
        let (tx, _rx) = unbounded();
        let ships: Vec<ShipMain<FakeChart>> = (0..6).map(|_| holder(tx.clone())).collect();
        let start = Instant::now();
        let e = play::<FakeChart>(99, &params(200, 200), mode, ships, None).unwrap();
        assert!(start.elapsed() < Duration::from_secs(20));
        assert_eq!(e.record().rounds.len(), 200);
        assert!(e.record().rounds.iter().all(|r| r.mode == mode));
        let again = replay::<FakeChart>(e.record()).unwrap();
        assert_eq!(&again[..], e.history());
        // Application order is the conflict order in every round.
        for r in &e.record().rounds {
            let got: Vec<ShipId> = r.applied.iter().map(|a| a.ship).collect();
            let want: Vec<ShipId> = round_order(base_order(99), r.round, |_| true).map(ShipId).collect();
            assert_eq!(got, want, "round {}", r.round);
        }
    }
}

#[test]
fn sequential_opens_one_ship_at_a_time_in_order() {
    let (tx, rx) = unbounded();
    let ships: Vec<ShipMain<FakeChart>> = (0..6).map(|_| holder(tx.clone())).collect();
    play::<FakeChart>(5, &params(1, 200), TurnMode::Sequential, ships, None).unwrap();
    std::thread::sleep(Duration::from_millis(100));
    let opens: Vec<ShipId> = std::iter::from_fn(|| rx.try_recv().ok())
        .filter(|(_, x)| *x == Seen::Open(1))
        .map(|(s, _)| s)
        .collect();
    let want: Vec<ShipId> = round_order(base_order(5), 1, |_| true).map(ShipId).collect();
    assert_eq!(opens, want);
}

#[test]
fn a_correct_declaration_ends_the_game_for_everybody() {
    let (tx, rx) = unbounded();
    let declarer = scripted(tx.clone(), Duration::ZERO, |_, r| {
        Some((r, if r == 3 { Action::Declare } else { Action::Hold }))
    });
    let mut ships: Vec<ShipMain<FakeChart>> = vec![declarer];
    for _ in 1..6 {
        ships.push(holder(tx.clone()));
    }
    let e = play::<FakeChart>(6, &params(50, 100), TurnMode::Simultaneous, ships, None).unwrap();
    assert_eq!(e.record().rounds.len(), 3);
    let m = seen(&rx);
    for s in ShipId::ALL {
        assert_eq!(overs(&m[&s]), vec![EndReason::Declared]);
        assert!(!m[&s].contains(&Seen::AfterOver));
    }
}

#[test]
fn without_ships_or_cartographer_it_still_ends() {
    let e = play::<FakeChart>(9, &params(3, 5), TurnMode::Sequential, Vec::new(), None).unwrap();
    assert_eq!(e.record().rounds.len(), 3);
}

#[test]
fn a_generation_error_is_returned_and_no_ship_starts() {
    let (tx, rx) = unbounded();
    let ships: Vec<ShipMain<FakeChart>> = (0..6).map(|_| holder(tx.clone())).collect();
    assert!(play::<FakeChart>(1, &params(0, 10), TurnMode::Simultaneous, ships, None).is_err());
    assert!(seen(&rx).is_empty(), "no Ship thread was spawned");
}

// --- Cartographer ---------------------------------------------------------

type State = AdmiraltyToCartographer<BTreeMap<ShipId, common::geometry::Cell>, fake::FakeEvent>;

/// Sends `ExpireTurn` for Ship 0 every 20 ms until a `State` arrives (at most 3 s).
fn expire_until_state(
    commands: &crossbeam_channel::Sender<CartographerToAdmiralty>,
    states: &Receiver<State>,
) -> Option<State> {
    let t = Instant::now();
    while t.elapsed() < Duration::from_secs(3) {
        let _ = commands.send(CartographerToAdmiralty::ExpireTurn { ship: ShipId(0) });
        if let Ok(s) = states.recv_timeout(Duration::from_millis(20)) {
            return Some(s);
        }
    }
    None
}

#[test]
fn cartographer_pause_dump_step_mode_expire_and_disconnect() {
    let (tx, _rx) = unbounded();
    // Ship 0 never answers and the deadline is 5 s: only ExpireTurn keeps rounds short.
    let mut ships: Vec<ShipMain<FakeChart>> = vec![silent(tx.clone())];
    for _ in 1..6 {
        ships.push(holder(tx.clone()));
    }
    let (link, (states, commands)) = cartographer_channels::<FakeChart>();
    // Paused before the first round: nothing is played.
    commands.send(CartographerToAdmiralty::Pause).unwrap();
    let game = std::thread::spawn(move || {
        play::<FakeChart>(8, &params(6, 5_000), TurnMode::Simultaneous, ships, Some(link)).unwrap()
    });
    std::thread::sleep(Duration::from_millis(200));
    assert!(states.try_recv().is_err(), "paused before round 1");
    // Dump answers while paused.
    commands.send(CartographerToAdmiralty::Dump).unwrap();
    let Ok(AdmiraltyToCartographer::State { round, state, .. }) = states.recv_timeout(Duration::from_secs(1)) else {
        panic!("no answer to Dump")
    };
    assert_eq!((round, state.len()), (1, 6));
    // Step: exactly one round, ended early by ExpireTurn, then paused again.
    commands.send(CartographerToAdmiralty::Step).unwrap();
    let Some(AdmiraltyToCartographer::State { round, mode, .. }) = expire_until_state(&commands, &states) else {
        panic!("Step did not play round 1")
    };
    assert_eq!((round, mode), (1, TurnMode::Simultaneous));
    std::thread::sleep(Duration::from_millis(300));
    assert!(states.try_recv().is_err(), "paused again after Step");
    // SetMode + Step: the next round is Sequential.
    commands
        .send(CartographerToAdmiralty::SetMode {
            mode: TurnMode::Sequential,
        })
        .unwrap();
    commands.send(CartographerToAdmiralty::Step).unwrap();
    let Some(AdmiraltyToCartographer::State { round, mode, .. }) = expire_until_state(&commands, &states) else {
        panic!("Step did not play round 2")
    };
    assert_eq!((round, mode), (2, TurnMode::Sequential));
    // Shorter deadline, resume, then the Cartographer goes away: the game still ends.
    commands
        .send(CartographerToAdmiralty::SetDeadline { deadline_ms: 10 })
        .unwrap();
    commands.send(CartographerToAdmiralty::Resume).unwrap();
    drop(commands);
    drop(states);
    let start = Instant::now();
    let e = game.join().unwrap();
    assert!(start.elapsed() < Duration::from_secs(3), "new deadline not used");
    assert_eq!(e.record().rounds.len(), 6);
    let modes: Vec<TurnMode> = e.record().rounds.iter().map(|r| r.mode).collect();
    assert_eq!(modes[0], TurnMode::Simultaneous);
    assert!(modes[1..].iter().all(|m| *m == TurnMode::Sequential));
}

#[test]
fn a_cartographer_that_leaves_while_paused_does_not_stop_the_game() {
    let (tx, _rx) = unbounded();
    let ships: Vec<ShipMain<FakeChart>> = (0..6).map(|_| holder(tx.clone())).collect();
    let (link, (states, commands)) = cartographer_channels::<FakeChart>();
    commands.send(CartographerToAdmiralty::Pause).unwrap();
    let game = std::thread::spawn(move || {
        play::<FakeChart>(12, &params(4, 50), TurnMode::Sequential, ships, Some(link)).unwrap()
    });
    std::thread::sleep(Duration::from_millis(100));
    drop(commands);
    drop(states);
    let e = game.join().unwrap();
    assert_eq!(e.record().rounds.len(), 4);
}

#[test]
fn a_cartographer_that_never_reads_does_not_slow_the_game() {
    let (tx, _rx) = unbounded();
    let ships: Vec<ShipMain<FakeChart>> = (0..6).map(|_| holder(tx.clone())).collect();
    // 40 rounds, one State each: far more than the channel holds.
    let (link, (_states, _commands)) = cartographer_channels::<FakeChart>();
    let start = Instant::now();
    let e = play::<FakeChart>(13, &params(40, 100), TurnMode::Simultaneous, ships, Some(link)).unwrap();
    assert!(start.elapsed() < Duration::from_secs(5), "took {:?}", start.elapsed());
    assert_eq!(e.record().rounds.len(), 40);
}
