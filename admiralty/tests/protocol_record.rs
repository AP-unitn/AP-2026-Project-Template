//! Tests for `protocol.rs` and `record.rs`.

use std::collections::{BTreeSet, HashSet};

use admiralty::protocol::{
    Action, AdmiraltyRejections, AdmiraltyToCartographer, AdmiraltyToShip, CartographerToAdmiralty, Chart, Delivered,
    EndReason, Letter, MAX_CHARS, MAX_CLUES, MAX_LETTERS, Report, ShipToAdmiralty, ToCartographer, ToShip, TurnMode,
    Welcome, mail_within_limits,
};
use admiralty::record::{Applied, GameRecord, RoundRecord, replay};
use common::clues::Clue;
use common::geometry::{Cell, DefaultMap, Map, Terrain};
use common::shared::{IslandId, Params, Round, Seed, ShipId, TurnToken};

// ---------------------------------------------------------------------------
// A minimal fake Chart, only for `replay`. Every applied action becomes an event
// `Did(seed, ship, action)` for that Ship; every round end becomes `End(round)`
// for everyone. Rules: a Ship cannot bombard itself, and `Declare` by Ship 0 ends
// the game. A `round_cap` of 0 makes `generate` fail.
// ---------------------------------------------------------------------------

#[derive(Clone, PartialEq, Eq, Debug)]
enum Ev {
    Did(Seed, ShipId, Action),
    End(Round),
}

#[derive(Clone, PartialEq, Eq, Debug)]
enum Rej {
    WrongRound(Round),
    StaleToken,
    TooMuchMail,
    SelfBombard,
}

impl AdmiraltyRejections for Rej {
    fn wrong_round(open: Round) -> Self {
        Rej::WrongRound(open)
    }
    fn stale_token() -> Self {
        Rej::StaleToken
    }
    fn too_much_mail() -> Self {
        Rej::TooMuchMail
    }
}

struct Fake {
    seed: Seed,
    params: Params,
    round: Round,
    over: bool,
    map: DefaultMap,
}

impl Chart for Fake {
    type ValidatedAction = (ShipId, Action);
    type Event = Ev;
    type ShipView = Round;
    type SpectatorView = (Round, bool);
    type Outcome = ShipId;
    type Rejection = Rej;
    type GenError = &'static str;
    type Map = DefaultMap;

    fn generate(seed: Seed, params: &Params) -> Result<Self, Self::GenError> {
        if params.round_cap == 0 {
            return Err("round_cap is zero");
        }
        Ok(Fake {
            seed,
            params: *params,
            round: 1,
            over: false,
            map: tiny_map(),
        })
    }
    fn validate(&self, ship: ShipId, action: &Action) -> Result<Self::ValidatedAction, Self::Rejection> {
        match action {
            Action::Bombard { target } if *target == ship => Err(Rej::SelfBombard),
            _ => Ok((ship, *action)),
        }
    }
    fn apply(&mut self, (ship, action): Self::ValidatedAction) -> Vec<Report<Self::Event>> {
        if action == Action::Declare && ship == ShipId(0) {
            self.over = true;
        }
        vec![Report {
            to: BTreeSet::from([ship]),
            event: Ev::Did(self.seed, ship, action),
        }]
    }
    fn advance_round(&mut self) -> Vec<Report<Self::Event>> {
        let ended = self.round;
        self.round += 1;
        vec![Report {
            to: ShipId::ALL.into_iter().collect(),
            event: Ev::End(ended),
        }]
    }
    fn view_for(&self, _ship: ShipId) -> Option<Self::ShipView> {
        Some(self.round)
    }
    fn spectator_view(&self) -> Self::SpectatorView {
        (self.round, self.over)
    }
    fn outcome(&self) -> Option<Self::Outcome> {
        self.over.then_some(ShipId(0))
    }
    fn params(&self) -> Params {
        self.params
    }
    fn map(&self) -> &Self::Map {
        &self.map
    }
    fn weather_seed(&self) -> Seed {
        self.seed ^ 1
    }
    fn round(&self) -> Round {
        self.round
    }
}

// Small builders shared by the tests below.

const ORIGIN: Cell = Cell { q: 0, r: 0 };

fn tiny_map() -> DefaultMap {
    DefaultMap::try_new(0, [(ORIGIN, Terrain::Clear)]).expect("a radius-0 map has exactly one cell")
}

fn clue() -> Clue {
    Clue::Within {
        centre: ORIGIN,
        radius: 1,
    }
}

fn letter(clues: usize, text: &str) -> Letter {
    Letter {
        to: ShipId(1),
        clues: vec![clue(); clues],
        text: text.to_owned(),
    }
}

fn round_of(round: Round, applied: &[(u8, Action)]) -> RoundRecord {
    RoundRecord {
        round,
        mode: TurnMode::Sequential,
        applied: applied
            .iter()
            .map(|&(s, action)| Applied {
                ship: ShipId(s),
                action,
            })
            .collect(),
        letters: Vec::new(),
    }
}

fn record(seed: Seed, rounds: Vec<RoundRecord>) -> GameRecord {
    let mut r = GameRecord::new(seed, Params::default());
    r.rounds = rounds;
    r
}

fn events(reports: &[Report<Ev>]) -> Vec<Ev> {
    reports.iter().map(|r| r.event.clone()).collect()
}

// ---------------------------------------------------------------------------
// Mail limits: the constants, then `mail_within_limits` at and just past each
// limit. Text is counted in characters, so multi-byte text gets its own cases.
// ---------------------------------------------------------------------------

#[test]
fn max_letters_is_three() {
    assert_eq!(MAX_LETTERS, 3);
}

#[test]
fn max_clues_is_four() {
    assert_eq!(MAX_CLUES, 4);
}

#[test]
fn max_chars_is_256() {
    assert_eq!(MAX_CHARS, 256);
}

#[test]
fn empty_outbox_is_allowed() {
    assert!(mail_within_limits(&[]));
}

#[test]
fn one_empty_letter_is_allowed() {
    assert!(mail_within_limits(&[letter(0, "")]));
}

#[test]
fn exactly_max_letters_is_allowed() {
    assert!(mail_within_limits(&vec![letter(0, "hi"); MAX_LETTERS]));
}

#[test]
fn one_letter_too_many_is_refused() {
    assert!(!mail_within_limits(&vec![letter(0, ""); MAX_LETTERS + 1]));
}

#[test]
fn exactly_max_clues_is_allowed() {
    assert!(mail_within_limits(&[letter(MAX_CLUES, "")]));
}

#[test]
fn one_clue_too_many_is_refused() {
    assert!(!mail_within_limits(&[letter(MAX_CLUES + 1, "")]));
}

#[test]
fn exactly_max_chars_is_allowed() {
    assert!(mail_within_limits(&[letter(0, &"a".repeat(MAX_CHARS))]));
}

#[test]
fn one_char_too_many_is_refused() {
    assert!(!mail_within_limits(&[letter(0, &"a".repeat(MAX_CHARS + 1))]));
}

#[test]
fn every_limit_at_once_is_allowed() {
    let full = vec![letter(MAX_CLUES, &"a".repeat(MAX_CHARS)); MAX_LETTERS];
    assert!(mail_within_limits(&full));
}

#[test]
fn two_byte_chars_count_once() {
    // 256 'è' = 512 bytes but 256 characters.
    assert!(mail_within_limits(&[letter(0, &"è".repeat(MAX_CHARS))]));
}

#[test]
fn two_byte_chars_over_the_limit_are_refused() {
    assert!(!mail_within_limits(&[letter(0, &"è".repeat(MAX_CHARS + 1))]));
}

#[test]
fn four_byte_chars_count_once() {
    assert!(mail_within_limits(&[letter(0, &"🦀".repeat(MAX_CHARS))]));
}

#[test]
fn combining_marks_count_as_separate_chars() {
    // 'e' + U+0301 is one visible letter but two `char`s.
    let pair = "e\u{301}";
    assert!(mail_within_limits(&[letter(0, &pair.repeat(MAX_CHARS / 2))]));
    assert!(!mail_within_limits(&[letter(0, &pair.repeat(MAX_CHARS / 2 + 1))]));
}

#[test]
fn one_bad_letter_spoils_the_outbox() {
    let outbox = [letter(0, ""), letter(MAX_CLUES + 1, ""), letter(0, "")];
    assert!(!mail_within_limits(&outbox));
}

#[test]
fn a_bad_last_letter_is_still_found() {
    let outbox = [letter(0, ""), letter(0, ""), letter(0, &"a".repeat(MAX_CHARS + 1))];
    assert!(!mail_within_limits(&outbox));
}

#[test]
fn limits_do_not_depend_on_recipient() {
    let mut l = letter(MAX_CLUES, "x");
    l.to = ShipId(5);
    assert!(mail_within_limits(&[l]));
}

// ---------------------------------------------------------------------------
// Action: copy, equality and debug output of the variants.
// ---------------------------------------------------------------------------

fn all_actions() -> [Action; 9] {
    [
        Action::Move { to: ORIGIN },
        Action::Moor { island: IslandId(0) },
        Action::AskClue,
        Action::Bombard { target: ShipId(1) },
        Action::ProposeAlliance { to: ShipId(1) },
        Action::AcceptAlliance { proposer: ShipId(1) },
        Action::BreakAlliance,
        Action::Declare,
        Action::Hold,
    ]
}

#[test]
fn every_action_equals_itself() {
    for a in all_actions() {
        assert_eq!(a, a);
    }
}

#[test]
fn different_variants_are_different() {
    let actions = all_actions();
    for (i, a) in actions.iter().enumerate() {
        for b in &actions[i + 1..] {
            assert_ne!(a, b);
        }
    }
}

#[test]
fn action_is_copy() {
    let a = Action::Bombard { target: ShipId(2) };
    let b = a;
    assert_eq!(a, b);
}

#[test]
fn move_compares_destination() {
    let other = Cell { q: 1, r: 0 };
    assert_ne!(Action::Move { to: ORIGIN }, Action::Move { to: other });
}

#[test]
fn bombard_compares_target() {
    assert_ne!(
        Action::Bombard { target: ShipId(1) },
        Action::Bombard { target: ShipId(2) }
    );
}

#[test]
fn action_debug_names_the_variant() {
    assert!(format!("{:?}", Action::Hold).contains("Hold"));
    assert!(format!("{:?}", Action::Moor { island: IslandId(3) }).contains("Moor"));
}

// ---------------------------------------------------------------------------
// Letter, Delivered, TurnMode, EndReason, Welcome: plain data that must keep
// what it is given.
// ---------------------------------------------------------------------------

#[test]
fn letter_clone_is_equal() {
    let l = letter(2, "ciao");
    assert_eq!(l.clone(), l);
}

#[test]
fn letters_with_different_text_differ() {
    assert_ne!(letter(0, "a"), letter(0, "b"));
}

#[test]
fn delivered_keeps_the_sender() {
    let d = Delivered {
        round: 4,
        clues: vec![clue()],
        text: "x".into(),
        from: ShipId(3),
    };
    assert_eq!(d.from, ShipId(3));
    assert_eq!(d.round, 4);
    assert_eq!(d.clone(), d);
}

#[test]
fn delivered_from_different_senders_differ() {
    let d = |from| Delivered {
        round: 1,
        clues: Vec::new(),
        text: String::new(),
        from,
    };
    assert_ne!(d(ShipId(0)), d(ShipId(1)));
}

#[test]
fn turn_modes_differ() {
    assert_ne!(TurnMode::Sequential, TurnMode::Simultaneous);
}

#[test]
fn end_reasons_differ() {
    assert_ne!(EndReason::Sunk, EndReason::Declared);
    assert_ne!(EndReason::Declared, EndReason::RoundCap);
    assert_ne!(EndReason::Sunk, EndReason::RoundCap);
}

#[test]
fn welcome_clone_keeps_every_field() {
    let w = Welcome {
        ship: ShipId(2),
        roster: ShipId::ALL.to_vec(),
        params: Params::default(),
        map: tiny_map(),
        weather_seed: 7,
    };
    let c = w.clone();
    assert_eq!(c.ship, ShipId(2));
    assert_eq!(c.roster.len(), 6);
    assert_eq!(c.params, Params::default());
    assert_eq!(c.map, w.map);
    assert_eq!(c.weather_seed, 7);
}

// ---------------------------------------------------------------------------
// The four channels. A `TurnToken` must never show up in debug output.
// ---------------------------------------------------------------------------

const NONCE: u64 = 987_654_321_123;

#[test]
fn round_open_debug_hides_the_nonce() {
    let m: ToShip<Fake> = AdmiraltyToShip::RoundOpen {
        round: 1,
        deadline_ms: 500,
        view: 1,
        token: TurnToken::new(NONCE),
    };
    assert!(!format!("{m:?}").contains(&NONCE.to_string()));
}

#[test]
fn submit_debug_hides_the_nonce() {
    let m = ShipToAdmiralty::Submit {
        round: 1,
        token: TurnToken::new(NONCE),
        action: Action::Hold,
        outbox: Vec::new(),
    };
    assert!(!format!("{m:?}").contains(&NONCE.to_string()));
}

#[test]
fn submit_token_matches_the_issued_one() {
    let m = ShipToAdmiralty::Submit {
        round: 1,
        token: TurnToken::new(NONCE),
        action: Action::Hold,
        outbox: Vec::new(),
    };
    let ShipToAdmiralty::Submit { token, .. } = m else {
        unreachable!("Submit is the only variant")
    };
    assert_eq!(token, TurnToken::new(NONCE));
    assert_ne!(token, TurnToken::new(NONCE + 1));
}

#[test]
fn welcome_message_wraps_welcome() {
    let m: ToShip<Fake> = AdmiraltyToShip::Welcome(Welcome {
        ship: ShipId(0),
        roster: ShipId::ALL.to_vec(),
        params: Params::default(),
        map: tiny_map(),
        weather_seed: 0,
    });
    assert!(matches!(m, AdmiraltyToShip::Welcome(w) if w.map.radius() == 0));
}

#[test]
fn round_result_carries_events_and_inbox() {
    let m: ToShip<Fake> = AdmiraltyToShip::RoundResult {
        round: 2,
        view: 2,
        events: vec![Ev::End(2)],
        inbox: Vec::new(),
    };
    assert!(matches!(m, AdmiraltyToShip::RoundResult { events, inbox, .. } if events.len() == 1 && inbox.is_empty()));
}

#[test]
fn game_over_may_have_no_outcome() {
    let m: ToShip<Fake> = AdmiraltyToShip::GameOver {
        round: 9,
        reason: EndReason::Sunk,
        outcome: None,
    };
    assert!(matches!(
        m,
        AdmiraltyToShip::GameOver {
            outcome: None,
            reason: EndReason::Sunk,
            ..
        }
    ));
}

#[test]
fn rejected_carries_the_chart_reason() {
    let m: ToShip<Fake> = AdmiraltyToShip::Rejected {
        round: 3,
        reason: Rej::SelfBombard,
    };
    assert!(matches!(
        m,
        AdmiraltyToShip::Rejected {
            reason: Rej::SelfBombard,
            round: 3
        }
    ));
}

#[test]
fn cartographer_commands_are_copy_and_comparable() {
    let c = CartographerToAdmiralty::SetDeadline { deadline_ms: 100 };
    let d = c;
    assert_eq!(c, d);
    assert_ne!(c, CartographerToAdmiralty::SetDeadline { deadline_ms: 200 });
}

#[test]
fn cartographer_commands_are_all_distinct() {
    let all = [
        CartographerToAdmiralty::Pause,
        CartographerToAdmiralty::Resume,
        CartographerToAdmiralty::Step,
        CartographerToAdmiralty::SetMode {
            mode: TurnMode::Sequential,
        },
        CartographerToAdmiralty::SetDeadline { deadline_ms: 1 },
        CartographerToAdmiralty::ExpireTurn { ship: ShipId(0) },
        CartographerToAdmiralty::Dump,
    ];
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            assert_ne!(a, b);
        }
    }
}

#[test]
fn expire_turn_compares_the_ship() {
    assert_ne!(
        CartographerToAdmiralty::ExpireTurn { ship: ShipId(0) },
        CartographerToAdmiralty::ExpireTurn { ship: ShipId(1) }
    );
}

#[test]
fn cartographer_state_carries_the_mode() {
    let m: ToCartographer<Fake> = AdmiraltyToCartographer::State {
        round: 1,
        state: (1, false),
        events: Vec::new(),
        mode: TurnMode::Simultaneous,
    };
    assert!(matches!(
        m,
        AdmiraltyToCartographer::State {
            mode: TurnMode::Simultaneous,
            ..
        }
    ));
}

// ---------------------------------------------------------------------------
// Report and AdmiraltyRejections.
// ---------------------------------------------------------------------------

#[test]
fn report_recipients_are_deduplicated() {
    let r = Report {
        to: [ShipId(1), ShipId(1), ShipId(2)].into_iter().collect(),
        event: Ev::End(1),
    };
    assert_eq!(r.to.len(), 2);
}

#[test]
fn report_recipients_are_ordered() {
    let r = Report {
        to: [ShipId(4), ShipId(0), ShipId(2)].into_iter().collect(),
        event: Ev::End(1),
    };
    let order: Vec<_> = r.to.into_iter().collect();
    assert_eq!(order, [ShipId(0), ShipId(2), ShipId(4)]);
}

#[test]
fn report_may_have_no_recipient() {
    let r = Report {
        to: BTreeSet::new(),
        event: Ev::End(1),
    };
    assert!(r.to.is_empty());
    assert_eq!(r.clone(), r);
}

#[test]
fn wrong_round_carries_the_open_round() {
    assert_eq!(Rej::wrong_round(5), Rej::WrongRound(5));
}

#[test]
fn admiralty_rejections_are_distinct() {
    let all = [Rej::wrong_round(1), Rej::stale_token(), Rej::too_much_mail()];
    assert_eq!(all.iter().map(|r| format!("{r:?}")).collect::<HashSet<_>>().len(), 3);
}

// ---------------------------------------------------------------------------
// GameRecord and its parts.
// ---------------------------------------------------------------------------

#[test]
fn new_record_is_empty() {
    assert!(GameRecord::new(1, Params::default()).rounds.is_empty());
}

#[test]
fn new_record_keeps_seed_and_params() {
    let p = Params::default().with_round_cap(10);
    let r = GameRecord::new(42, p);
    assert_eq!(r.seed, 42);
    assert_eq!(r.params, p);
}

#[test]
fn record_clone_is_equal() {
    let r = record(3, vec![round_of(1, &[(0, Action::Hold)])]);
    assert_eq!(r.clone(), r);
}

#[test]
fn records_with_different_seeds_differ() {
    assert_ne!(record(1, Vec::new()), record(2, Vec::new()));
}

#[test]
fn round_record_keeps_application_order() {
    let r = round_of(1, &[(2, Action::Hold), (0, Action::Declare)]);
    assert_eq!(r.applied[0].ship, ShipId(2));
    assert_eq!(r.applied[1].action, Action::Declare);
}

#[test]
fn round_record_keeps_the_real_sender() {
    let mut r = round_of(1, &[]);
    r.letters.push((ShipId(4), letter(1, "x")));
    assert_eq!(r.letters[0].0, ShipId(4));
}

// ---------------------------------------------------------------------------
// replay, on the fake Chart.
// ---------------------------------------------------------------------------

#[test]
fn replay_of_an_empty_record_is_empty() {
    assert_eq!(
        replay::<Fake>(&record(1, Vec::new())).unwrap(),
        Vec::<Vec<Report<Ev>>>::new()
    );
}

#[test]
fn replay_propagates_the_generation_error() {
    let r = GameRecord::new(1, Params::default().with_round_cap(0));
    assert_eq!(replay::<Fake>(&r), Err("round_cap is zero"));
}

#[test]
fn replay_gives_one_list_per_round() {
    let r = record(1, vec![round_of(1, &[]), round_of(2, &[]), round_of(3, &[])]);
    assert_eq!(replay::<Fake>(&r).unwrap().len(), 3);
}

#[test]
fn a_round_without_actions_only_advances() {
    let out = replay::<Fake>(&record(1, vec![round_of(1, &[])])).unwrap();
    assert_eq!(events(&out[0]), [Ev::End(1)]);
}

#[test]
fn actions_come_before_the_round_end_in_order() {
    let out = replay::<Fake>(&record(
        9,
        vec![round_of(1, &[(1, Action::Hold), (2, Action::AskClue)])],
    ))
    .unwrap();
    assert_eq!(
        events(&out[0]),
        [
            Ev::Did(9, ShipId(1), Action::Hold),
            Ev::Did(9, ShipId(2), Action::AskClue),
            Ev::End(1)
        ]
    );
}

#[test]
fn rounds_are_numbered_by_the_chart() {
    let out = replay::<Fake>(&record(1, vec![round_of(1, &[]), round_of(2, &[])])).unwrap();
    assert_eq!(events(&out[1]), [Ev::End(2)]);
}

#[test]
fn a_refused_action_is_skipped_not_panicking() {
    let out = replay::<Fake>(&record(
        1,
        vec![round_of(
            1,
            &[(1, Action::Bombard { target: ShipId(1) }), (2, Action::Hold)],
        )],
    ))
    .unwrap();
    assert_eq!(events(&out[0]), [Ev::Did(1, ShipId(2), Action::Hold), Ev::End(1)]);
}

#[test]
fn game_over_skips_advance_round() {
    let out = replay::<Fake>(&record(1, vec![round_of(1, &[(0, Action::Declare)])])).unwrap();
    assert_eq!(events(&out[0]), [Ev::Did(1, ShipId(0), Action::Declare)]);
}

#[test]
fn reports_keep_their_recipients() {
    let out = replay::<Fake>(&record(1, vec![round_of(1, &[(3, Action::Hold)])])).unwrap();
    assert_eq!(out[0][0].to, BTreeSet::from([ShipId(3)]));
    assert_eq!(out[0][1].to.len(), 6);
}

#[test]
fn replay_is_deterministic() {
    let r = record(
        5,
        vec![round_of(1, &[(1, Action::Hold)]), round_of(2, &[(2, Action::Declare)])],
    );
    assert_eq!(replay::<Fake>(&r).unwrap(), replay::<Fake>(&r).unwrap());
}

#[test]
fn replay_uses_the_recorded_seed() {
    let a = replay::<Fake>(&record(1, vec![round_of(1, &[(1, Action::Hold)])])).unwrap();
    let b = replay::<Fake>(&record(2, vec![round_of(1, &[(1, Action::Hold)])])).unwrap();
    assert_ne!(a, b);
}

#[test]
fn replay_does_not_change_the_record() {
    let r = record(1, vec![round_of(1, &[(0, Action::Hold)])]);
    let before = r.clone();
    let _ = replay::<Fake>(&r);
    assert_eq!(r, before);
}

#[test]
fn letters_do_not_change_the_replay() {
    let plain = record(1, vec![round_of(1, &[(1, Action::Hold)])]);
    let mut with_mail = plain.clone();
    with_mail.rounds[0].letters.push((ShipId(1), letter(1, "x")));
    assert_eq!(replay::<Fake>(&plain).unwrap(), replay::<Fake>(&with_mail).unwrap());
}
