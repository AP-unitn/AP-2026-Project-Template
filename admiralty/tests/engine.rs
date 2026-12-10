//! The engine without threads: order, checks, mail, sinking, end of game, replay.

#![allow(clippy::unnecessary_wraps, clippy::too_many_lines, clippy::decimal_bitwise_operands)]

mod fake;

use std::collections::BTreeMap;

use admiralty::conflict_order::{base_order, round_order};
use admiralty::engine::{Engine, Outgoing};
use admiralty::protocol::{
    Action, AdmiraltyToCartographer, AdmiraltyToShip, EndReason, Letter, ShipToAdmiralty, TurnMode,
};
use admiralty::record::replay;
use common::clues::Clue;
use common::geometry::Cell;
use common::shared::{ShipId, TurnToken};
use fake::{FakeChart, FakeEvent, FakeRejection, params};
use proptest::prelude::*;

type E = Engine<FakeChart>;

fn engine(seed: u64, cap: u32, mode: TurnMode) -> E {
    E::start(seed, &params(cap, 50), mode).unwrap()
}

/// Opens the round for every afloat Ship with nonce = 100 + id.
fn open_all(e: &mut E) -> Vec<ShipId> {
    let order = e.begin_round();
    for &s in &order {
        assert!(e.open_for(s, 50, 100 + u64::from(s.0)).is_some());
    }
    order
}

fn submit(e: &E, s: ShipId, action: Action, outbox: Vec<Letter>) -> Option<ShipToAdmiralty> {
    Some(ShipToAdmiralty::Submit {
        round: e.round().unwrap(),
        token: TurnToken::new(100 + u64::from(s.0)),
        action,
        outbox,
    })
}

fn letter(to: u8, text: &str) -> Letter {
    Letter {
        to: ShipId(to),
        clues: Vec::new(),
        text: text.into(),
    }
}

/// Collected messages per Ship.
fn by_ship(out: Vec<Outgoing<FakeChart>>) -> BTreeMap<ShipId, Vec<fake::Msg>> {
    let mut m: BTreeMap<ShipId, Vec<fake::Msg>> = BTreeMap::new();
    for o in out {
        if let Outgoing::Ship(s, msg) = o {
            m.entry(s).or_default().push(msg);
        }
    }
    m
}

fn rejections(out: &[Outgoing<FakeChart>]) -> Vec<(ShipId, FakeRejection)> {
    out.iter()
        .filter_map(|o| match o {
            Outgoing::Ship(s, AdmiraltyToShip::Rejected { reason, .. }) => Some((*s, reason.clone())),
            _ => None,
        })
        .collect()
}

/// Round and events of a `Dump`.
fn dumped(e: &E) -> (u32, Vec<FakeEvent>) {
    match e.dump() {
        AdmiraltyToCartographer::State { round, events, .. } => (round, events),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn round_order_follows_decision_63_and_rotates() {
    for seed in [0u64, 7, 42, u64::MAX] {
        let mut e = engine(seed, 20, TurnMode::Simultaneous);
        for round in 1..=7 {
            let order = open_all(&mut e);
            let expected: Vec<ShipId> = round_order(base_order(seed), round, |_| true).map(ShipId).collect();
            assert_eq!(order, expected);
            for &s in &order {
                e.submit(s, None);
            }
            e.finish_round();
            let applied: Vec<ShipId> = e
                .chart()
                .log
                .iter()
                .filter(|(r, _, _)| *r == round)
                .map(|(_, s, _)| *s)
                .collect();
            assert_eq!(applied, expected, "applied in the conflict order");
        }
    }
}

#[test]
fn silence_is_hold_and_double_submit_is_ignored() {
    let mut e = engine(1, 5, TurnMode::Simultaneous);
    open_all(&mut e);
    let s = ShipId(2);
    e.submit(s, None);
    let again = submit(&e, s, Action::Declare, Vec::new());
    e.submit(s, again);
    assert_eq!(e.chart().log, vec![(1, s, Action::Hold)]);
}

#[test]
fn stale_token_and_wrong_round() {
    let mut e = engine(1, 5, TurnMode::Simultaneous);
    open_all(&mut e);
    let bad = Some(ShipToAdmiralty::Submit {
        round: 1,
        token: TurnToken::new(999),
        action: Action::Declare,
        outbox: Vec::new(),
    });
    let out = e.submit(ShipId(0), bad);
    assert_eq!(rejections(&out), vec![(ShipId(0), FakeRejection::StaleToken)]);
    let late = Some(ShipToAdmiralty::Submit {
        round: 0,
        token: TurnToken::new(101),
        action: Action::Declare,
        outbox: Vec::new(),
    });
    let out = e.submit(ShipId(1), late);
    assert!(rejections(&out).is_empty(), "a closed round is discarded, not answered");
    assert!(e.chart().log.iter().all(|(_, _, a)| *a == Action::Hold));
}

#[test]
fn mail_limits_count_characters_and_reject_the_whole_submission() {
    let cases: Vec<(Vec<Letter>, bool)> = vec![
        (vec![letter(1, "a"), letter(2, "b"), letter(3, "c")], true),
        (
            vec![letter(1, "a"), letter(2, "b"), letter(3, "c"), letter(4, "d")],
            false,
        ),
        (vec![letter(1, &"è".repeat(256))], true), // 512 bytes, 256 characters
        (vec![letter(1, &"è".repeat(257))], false),
        (
            vec![Letter {
                to: ShipId(1),
                clues: vec![
                    Clue::Within {
                        centre: Cell { q: 0, r: 0 },
                        radius: 1
                    };
                    4
                ],
                text: String::new(),
            }],
            true,
        ),
        (
            vec![Letter {
                to: ShipId(1),
                clues: vec![
                    Clue::Within {
                        centre: Cell { q: 0, r: 0 },
                        radius: 1
                    };
                    5
                ],
                text: String::new(),
            }],
            false,
        ),
    ];
    for (outbox, ok) in cases {
        let mut e = engine(3, 5, TurnMode::Simultaneous);
        open_all(&mut e);
        let sub = submit(&e, ShipId(0), Action::Declare, outbox);
        let out = e.submit(ShipId(0), sub);
        if ok {
            assert!(rejections(&out).is_empty());
            assert_eq!(e.chart().log.last().map(|l| l.2), Some(Action::Declare));
        } else {
            assert_eq!(rejections(&out), vec![(ShipId(0), FakeRejection::TooMuchMail)]);
            assert_eq!(
                e.chart().log.last().map(|l| l.2),
                Some(Action::Hold),
                "the action goes too"
            );
        }
    }
}

#[test]
fn chart_refusal_is_rejected_and_hold() {
    let mut e = engine(1, 5, TurnMode::Simultaneous);
    open_all(&mut e);
    let sub = submit(
        &e,
        ShipId(3),
        Action::Move {
            to: Cell {
                q: i32::MAX,
                r: i32::MIN,
            },
        },
        Vec::new(),
    );
    let out = e.submit(ShipId(3), sub);
    assert_eq!(rejections(&out), vec![(ShipId(3), FakeRejection::NotANeighbour)]);
    assert_eq!(e.chart().log, vec![(1, ShipId(3), Action::Hold)]);
}

#[test]
fn letters_are_stamped_and_dropped_when_undeliverable() {
    let mut e = engine(5, 5, TurnMode::Simultaneous);
    let order = open_all(&mut e);
    // Ship 4 sinks this round: two shots from 1 (hull 2), applied before or after its letter.
    let mut out = Vec::new();
    for &s in &order {
        let sub = match s.0 {
            0 => submit(
                &e,
                s,
                Action::Hold,
                vec![letter(1, "hi"), letter(0, "me"), letter(9, "nobody")],
            ),
            1 => submit(&e, s, Action::Bombard { target: ShipId(4) }, vec![letter(4, "doomed")]),
            2 => submit(&e, s, Action::Bombard { target: ShipId(4) }, Vec::new()),
            _ => None,
        };
        out.extend(e.submit(s, sub));
    }
    out.extend(e.finish_round());
    let m = by_ship(out);
    let inbox_of = |s: u8| -> Vec<(ShipId, String)> {
        m.get(&ShipId(s))
            .into_iter()
            .flatten()
            .filter_map(|msg| match msg {
                AdmiraltyToShip::RoundResult { inbox, .. } => {
                    Some(inbox.iter().map(|d| (d.from, d.text.clone())).collect::<Vec<_>>())
                }
                _ => None,
            })
            .flatten()
            .collect()
    };
    assert_eq!(
        inbox_of(1),
        vec![(ShipId(0), "hi".to_string())],
        "from is the real sender"
    );
    assert!(inbox_of(0).is_empty(), "no letters to oneself");
    // Ship 4 sank: exactly one GameOver, no RoundResult, no letter.
    let four = m.get(&ShipId(4)).unwrap();
    assert_eq!(four.len(), 1);
    assert!(matches!(
        four[0],
        AdmiraltyToShip::GameOver {
            reason: EndReason::Sunk,
            outcome: None,
            ..
        }
    ));
}

#[test]
fn a_sunk_ship_is_skipped_and_never_opened_again() {
    let mut e = engine(11, 10, TurnMode::Sequential);
    let order = e.begin_round();
    // Everybody bombards Ship 5 until it sinks; then its own turn is skipped.
    for &s in &order {
        let action = if s.0 == 5 {
            Action::Bombard { target: ShipId(0) }
        } else {
            Action::Bombard { target: ShipId(5) }
        };
        if e.open_for(s, 50, 100 + u64::from(s.0)).is_some() {
            let sub = submit(&e, s, action, Vec::new());
            e.submit(s, sub);
        }
    }
    e.finish_round();
    let log = &e.chart().log;
    let shots: Vec<usize> = log
        .iter()
        .enumerate()
        .filter(|(_, l)| l.2 == Action::Bombard { target: ShipId(5) })
        .map(|(i, _)| i)
        .collect();
    let sunk_at = shots[1]; // hull 2: the second shot sinks it
    assert!(
        log.iter().enumerate().all(|(i, l)| l.1 != ShipId(5) || i < sunk_at),
        "no action after sinking"
    );
    assert_eq!(
        shots.len(),
        2,
        "later shots at the wreck are refused by the Chart and become Hold"
    );
    let order2 = e.begin_round();
    assert!(!order2.contains(&ShipId(5)));
    assert!(e.open_for(ShipId(5), 50, 1).is_none());
}

#[test]
fn correct_declaration_stops_the_round() {
    // Find a seed where Ship 0 is not last, so something is left unapplied.
    let seed = (0..100)
        .find(|&s| round_order(base_order(s), 1, |_| true).last() != Some(0))
        .unwrap();
    let mut e = engine(seed, 10, TurnMode::Simultaneous);
    let order = open_all(&mut e);
    let mut out = Vec::new();
    for &s in &order {
        let a = if s.0 == 0 { Action::Declare } else { Action::Hold };
        let sub = submit(&e, s, a, Vec::new());
        out.extend(e.submit(s, sub));
    }
    let pos0 = order.iter().position(|s| s.0 == 0).unwrap();
    assert_eq!(e.chart().log.len(), pos0 + 1, "nothing applied after the declaration");
    out.extend(e.finish_round());
    assert_eq!(e.chart().advances, 0, "no advance_round after the game ended");
    assert!(e.is_over());
    let m = by_ship(out);
    for s in ShipId::ALL {
        let msgs = m.get(&s).unwrap();
        assert!(matches!(msgs[msgs.len() - 2], AdmiraltyToShip::RoundResult { .. }));
        assert!(matches!(
            msgs[msgs.len() - 1],
            AdmiraltyToShip::GameOver {
                reason: EndReason::Declared,
                outcome: Some(_),
                ..
            }
        ));
    }
    assert!(e.begin_round().is_empty());
}

#[test]
fn round_cap_ends_with_one_game_over_each() {
    let mut e = engine(2, 3, TurnMode::Simultaneous);
    let mut overs = BTreeMap::new();
    for _ in 0..10 {
        let order = open_all(&mut e);
        for &s in &order {
            e.submit(s, None);
        }
        for (s, msgs) in by_ship(e.finish_round()) {
            for m in msgs {
                if let AdmiraltyToShip::GameOver { reason, .. } = m {
                    assert_eq!(reason, EndReason::RoundCap);
                    *overs.entry(s).or_insert(0) += 1;
                }
            }
        }
        if e.is_over() {
            break;
        }
    }
    assert_eq!(e.record().rounds.len(), 3);
    assert_eq!(overs.len(), 6);
    assert!(overs.values().all(|&n| n == 1));
}

#[test]
fn generation_error_is_returned() {
    assert!(E::start(1, &params(0, 10), TurnMode::Simultaneous).is_err());
}

#[test]
fn welcome_carries_params_map_and_weather_seed_only() {
    let e = engine(77, 5, TurnMode::Simultaneous);
    let w = e.welcomes();
    assert_eq!(w.len(), 6);
    for (s, m) in w {
        let AdmiraltyToShip::Welcome(w) = m else { panic!() };
        assert_eq!(w.ship, s);
        assert_eq!(w.roster, ShipId::ALL.to_vec());
        assert_eq!(w.weather_seed, 77 ^ 0x5EA);
        assert_ne!(w.weather_seed, 77, "never the game seed");
    }
}

// ---------- calls out of place: ignored, never a panic ----------

#[test]
fn nothing_happens_outside_a_round() {
    let mut e = engine(4, 5, TurnMode::Simultaneous);
    assert_eq!(e.round(), None);
    assert!(e.open_for(ShipId(0), 50, 1).is_none());
    assert!(e.submit(ShipId(0), None).is_empty());
    assert!(e.finish_round().is_empty());
    assert!(e.chart().log.is_empty());
    assert!(e.record().rounds.is_empty());
}

#[test]
fn open_for_refuses_a_ship_already_done_or_out_of_range() {
    let mut e = engine(4, 5, TurnMode::Sequential);
    e.begin_round();
    assert!(e.open_for(ShipId(6), 50, 1).is_none(), "not a Ship of the game");
    assert!(e.open_for(ShipId(2), 50, 102).is_some());
    e.submit(ShipId(2), None);
    assert!(e.open_for(ShipId(2), 50, 102).is_none(), "its turn is over");
    assert!(e.submit(ShipId(6), None).is_empty());
}

#[test]
fn a_token_is_valid_for_one_round_only() {
    let mut e = engine(8, 5, TurnMode::Simultaneous);
    open_all(&mut e);
    for s in ShipId::ALL {
        e.submit(s, None);
    }
    e.finish_round();
    let order = e.begin_round();
    for &s in &order {
        assert!(e.open_for(s, 50, 200 + u64::from(s.0)).is_some());
    }
    // Same round number, but the token of round 1.
    let old = submit(&e, ShipId(0), Action::Declare, Vec::new());
    let out = e.submit(ShipId(0), old);
    assert_eq!(rejections(&out), vec![(ShipId(0), FakeRejection::StaleToken)]);
    assert_eq!(e.chart().log.last(), Some(&(2, ShipId(0), Action::Hold)));
}

// ---------- mode, record, Cartographer ----------

#[test]
fn a_new_mode_starts_with_the_next_round() {
    let mut e = engine(6, 5, TurnMode::Simultaneous);
    for mode in [TurnMode::Sequential, TurnMode::Simultaneous] {
        let order = open_all(&mut e);
        e.set_mode(mode);
        assert_eq!(e.mode(), mode);
        for &s in &order {
            e.submit(s, None);
        }
        e.finish_round();
    }
    let modes: Vec<TurnMode> = e.record().rounds.iter().map(|r| r.mode).collect();
    assert_eq!(modes, vec![TurnMode::Simultaneous, TurnMode::Sequential]);
}

#[test]
fn accepted_letters_are_recorded_with_their_real_sender() {
    let mut e = engine(12, 5, TurnMode::Simultaneous);
    open_all(&mut e);
    let sub = submit(&e, ShipId(3), Action::Hold, vec![letter(1, "ciao")]);
    e.submit(ShipId(3), sub);
    let refused = submit(&e, ShipId(4), Action::Hold, vec![letter(1, &"x".repeat(257))]);
    e.submit(ShipId(4), refused);
    e.finish_round();
    let letters = &e.record().rounds[0].letters;
    assert_eq!(letters.len(), 1, "a refused outbox is not recorded");
    assert_eq!(letters[0].0, ShipId(3));
    assert_eq!(letters[0].1.text, "ciao");
}

#[test]
fn the_cartographer_gets_one_state_per_round_and_dump_shows_the_round_so_far() {
    let mut e = engine(13, 5, TurnMode::Simultaneous);
    let order = open_all(&mut e);
    let first = order[0];
    let sub = submit(&e, first, Action::Hold, Vec::new());
    e.submit(first, sub);
    let (round, events) = dumped(&e);
    assert_eq!(round, 1);
    assert_eq!(events, vec![FakeEvent::Held(first)]);
    for &s in &order[1..] {
        e.submit(s, None);
    }
    let out = e.finish_round();
    let states: Vec<usize> = out
        .iter()
        .enumerate()
        .filter(|(_, o)| matches!(o, Outgoing::Cartographer(_)))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(states.len(), 1);
    let (_, events) = dumped(&e);
    assert!(events.is_empty(), "no round in progress");
}

#[test]
fn a_simple_game_replays_exactly() {
    let mut e = engine(21, 4, TurnMode::Sequential);
    while !e.is_over() {
        let order = e.begin_round();
        for &s in &order {
            if e.open_for(s, 50, 100 + u64::from(s.0)).is_some() {
                let target = ShipId((s.0 + 1) % 6);
                let sub = submit(&e, s, Action::Bombard { target }, Vec::new());
                e.submit(s, sub);
            }
        }
        e.finish_round();
    }
    assert!(
        e.history()
            .iter()
            .flatten()
            .any(|r| matches!(r.event, FakeEvent::Sunk(_)))
    );
    let again = replay::<FakeChart>(e.record()).unwrap();
    assert_eq!(&again[..], e.history());
}

#[test]
fn with_chart_behaves_like_start() {
    let chart = <FakeChart as admiralty::protocol::Chart>::generate(5, &params(5, 50)).unwrap();
    let mut a = E::with_chart(chart, 5, TurnMode::Simultaneous);
    let mut b = engine(5, 5, TurnMode::Simultaneous);
    assert_eq!(a.begin_round(), b.begin_round());
}

// ---------- property tests ----------

#[derive(Debug, Clone)]
enum Sub {
    Silent,
    Good(Action, Vec<Letter>),
    BadToken(Action),
    WrongRound(u32, Action),
}

fn arb_action() -> impl Strategy<Value = Action> {
    let cell = (any::<i32>(), any::<i32>()).prop_map(|(q, r)| Cell { q, r });
    let near = (-1i32..=1, -1i32..=1, 0i32..6).prop_map(|(dq, dr, s)| Cell { q: 10 * s + dq, r: dr });
    prop_oneof![
        4 => Just(Action::Hold),
        2 => near.prop_map(|to| Action::Move { to }),
        1 => cell.prop_map(|to| Action::Move { to }),
        2 => any::<u8>().prop_map(|t| Action::Bombard { target: ShipId(t % 8) }),
        1 => Just(Action::Declare),
        1 => Just(Action::AskClue),
        1 => Just(Action::BreakAlliance),
    ]
}

fn arb_letter() -> impl Strategy<Value = Letter> {
    (
        any::<u8>(),
        0usize..6,
        prop_oneof![Just(String::new()), "[a-zè€]{0,300}"],
    )
        .prop_map(|(to, n, text)| Letter {
            to: ShipId(to % 8),
            clues: vec![
                Clue::Beyond {
                    centre: Cell { q: 0, r: 0 },
                    radius: 1
                };
                n
            ],
            text,
        })
}

fn arb_sub() -> impl Strategy<Value = Sub> {
    prop_oneof![
        2 => Just(Sub::Silent),
        6 => (arb_action(), prop::collection::vec(arb_letter(), 0..5)).prop_map(|(a, l)| Sub::Good(a, l)),
        1 => arb_action().prop_map(Sub::BadToken),
        1 => (any::<u32>(), arb_action()).prop_map(|(r, a)| Sub::WrongRound(r, a)),
    ]
}

/// Plays a whole game with scripted submissions, checking the message contract.
fn play(seed: u64, cap: u32, modes: &[bool], script: &[[Sub; 6]]) -> Result<E, TestCaseError> {
    let mut e = engine(seed, cap, TurnMode::Simultaneous);
    let mut over_count: BTreeMap<ShipId, u32> = BTreeMap::new();
    for (i, subs) in script.iter().enumerate() {
        if e.is_over() {
            break;
        }
        e.set_mode(if modes.get(i).copied().unwrap_or(false) {
            TurnMode::Sequential
        } else {
            TurnMode::Simultaneous
        });
        let afloat_before = e.afloat();
        let order = e.begin_round();
        prop_assert_eq!(
            order.iter().copied().collect::<std::collections::BTreeSet<_>>(),
            afloat_before.iter().copied().collect()
        );
        let round = e.round().unwrap();
        let mut out = Vec::new();
        for &s in &order {
            if e.open_for(s, 10, 100 + u64::from(s.0)).is_none() {
                continue;
            }
            let sub = match &subs[usize::from(s.0)] {
                Sub::Silent => None,
                Sub::Good(a, l) => Some(ShipToAdmiralty::Submit {
                    round,
                    token: TurnToken::new(100 + u64::from(s.0)),
                    action: *a,
                    outbox: l.clone(),
                }),
                Sub::BadToken(a) => Some(ShipToAdmiralty::Submit {
                    round,
                    token: TurnToken::new(7),
                    action: *a,
                    outbox: Vec::new(),
                }),
                Sub::WrongRound(r, a) => Some(ShipToAdmiralty::Submit {
                    round: *r,
                    token: TurnToken::new(100 + u64::from(s.0)),
                    action: *a,
                    outbox: Vec::new(),
                }),
            };
            out.extend(e.submit(s, sub));
        }
        out.extend(e.finish_round());
        let m = by_ship(out);
        for (s, msgs) in &m {
            prop_assert!(
                over_count.get(s).copied().unwrap_or(0) == 0,
                "message after GameOver to {:?}",
                s
            );
            let results = msgs
                .iter()
                .filter(|x| matches!(x, AdmiraltyToShip::RoundResult { .. }))
                .count();
            let overs = msgs
                .iter()
                .filter(|x| matches!(x, AdmiraltyToShip::GameOver { .. }))
                .count();
            prop_assert!(results <= 1 && overs <= 1);
            if overs == 1 {
                prop_assert!(
                    matches!(msgs.last(), Some(AdmiraltyToShip::GameOver { .. })),
                    "GameOver is the last message"
                );
                *over_count.entry(*s).or_insert(0) += 1;
            }
            if let Some(AdmiraltyToShip::GameOver {
                reason: EndReason::Sunk,
                ..
            }) = msgs.last()
            {
                prop_assert_eq!(results, 0, "no RoundResult for a sunk Ship");
            }
            for x in msgs {
                if let AdmiraltyToShip::RoundResult { inbox, .. } = x {
                    for d in inbox {
                        prop_assert_ne!(d.from, *s);
                        prop_assert!(d.text.chars().count() <= 256);
                    }
                }
            }
        }
        for s in e.afloat() {
            prop_assert!(
                m.get(&s)
                    .is_some_and(|v| v.iter().any(|x| matches!(x, AdmiraltyToShip::RoundResult { .. }))),
                "afloat Ship {:?} got no result",
                s
            );
        }
    }
    if e.is_over() {
        prop_assert!(
            over_count.len() == 6 && over_count.values().all(|&n| n == 1),
            "every Ship gets exactly one GameOver: {:?}",
            over_count
        );
    }
    Ok(e)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]

    /// Hostile submissions never panic, the message contract holds, and the record replays exactly.
    #[test]
    fn hostile_games_keep_the_contract_and_replay(seed: u64, cap in 1u32..12, modes in prop::collection::vec(any::<bool>(), 12),
                                                  script in prop::collection::vec(prop::array::uniform6(arb_sub()), 1..14)) {
        let e = play(seed, cap, &modes, &script)?;
        let again = replay::<FakeChart>(e.record()).unwrap();
        prop_assert_eq!(&again[..], e.history());
        // The record holds only applied actions, in order, and matches the Chart's own log.
        let applied: Vec<(u32, ShipId, Action)> = e.record().rounds.iter().flat_map(|r| r.applied.iter().map(move |a| (r.round, a.ship, a.action))).collect();
        prop_assert_eq!(applied, e.chart().log.clone());
    }

    /// Simultaneous and Sequential apply the same actions in the same order.
    #[test]
    fn modes_apply_in_the_same_order(seed: u64, script in prop::collection::vec(prop::array::uniform6(arb_sub()), 1..8)) {
        let a = play(seed, 20, &[false; 12], &script)?;
        let b = play(seed, 20, &[true; 12], &script)?;
        prop_assert_eq!(&a.chart().log, &b.chart().log);
    }
}

#[test]
fn events_go_only_to_their_recipients() {
    let mut e = engine(9, 5, TurnMode::Simultaneous);
    let order = open_all(&mut e);
    let mut out = Vec::new();
    for &s in &order {
        let sub = if s.0 == 1 {
            submit(&e, s, Action::Bombard { target: ShipId(2) }, Vec::new())
        } else {
            None
        };
        out.extend(e.submit(s, sub));
    }
    out.extend(e.finish_round());
    for (s, msgs) in by_ship(out) {
        for m in msgs {
            if let AdmiraltyToShip::RoundResult { events, .. } = m {
                let fired = events.iter().any(|ev| matches!(ev, FakeEvent::Fired { .. }));
                assert_eq!(fired, s.0 == 1 || s.0 == 2, "Fired goes to shooter and target only");
            }
        }
    }
}
