//! Protocol messages and the `Chart` interface used by the Admiralty.
//!
//! Provisional: the WG `messages` and `views` crates are still empty at the pinned
//! revision. Types the WG has not settled are left to the Chart as associated types.

use std::collections::BTreeSet;
use std::fmt::Debug;

use common::clues::Clue;
use common::geometry::{Cell, Map};
use common::shared::{IslandId, Params, Round, Seed, ShipId, TurnToken};

// Mail limits per submission (Protocol §11.1).
/// Letters per submission.
pub const MAX_LETTERS: usize = 3;
/// Clues per letter.
pub const MAX_CLUES: usize = 4;
/// Characters (not bytes) per letter.
pub const MAX_CHARS: usize = 256;

// One action per Ship per round (Protocol §7.1). `Hold` is also what a late,
// rejected or silent Ship plays.
/// A Ship's action for one round.
#[non_exhaustive]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Action {
    /// Sail to a neighbouring cell.
    Move {
        /// Destination.
        to: Cell,
    },
    /// Moor at an adjacent Island.
    Moor {
        /// The Island.
        island: IslandId,
    },
    /// Ask the moored Island for its clue.
    AskClue,
    /// Fire at a Ship.
    Bombard {
        /// The target.
        target: ShipId,
    },
    /// Propose an alliance.
    ProposeAlliance {
        /// Who to ally with.
        to: ShipId,
    },
    /// Accept a proposal.
    AcceptAlliance {
        /// Who proposed.
        proposer: ShipId,
    },
    /// Leave the current alliance.
    BreakAlliance,
    /// Declare the Treasure in the Ship's own cell.
    Declare,
    /// Do nothing.
    Hold,
}

// A Ship writes a `Letter`; the recipient gets a `Delivered`. `from` is stamped by
// the Admiralty from the channel it arrived on, so it cannot be forged. Clues may be false.
/// A letter as sent by a Ship.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Letter {
    /// Recipient.
    pub to: ShipId,
    /// Clues, not necessarily true.
    pub clues: Vec<Clue>,
    /// Free text.
    pub text: String,
}

/// A letter as received by a Ship.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Delivered {
    /// Round it was sent in.
    pub round: Round,
    /// Clues, as sent.
    pub clues: Vec<Clue>,
    /// Text, as sent.
    pub text: String,
    /// Real sender.
    pub from: ShipId,
}

/// Scheduling mode, never told to a Ship.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum TurnMode {
    /// One Ship at a time, in conflict order.
    Sequential,
    /// Every Ship at once.
    Simultaneous,
}

/// Why the game is over for a Ship.
#[non_exhaustive]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum EndReason {
    /// The Ship sank.
    Sunk,
    /// The Treasure was declared correctly.
    Declared,
    /// The round cap was reached.
    RoundCap,
}

/// First message to a Ship. `M` is the Chart's map type.
#[derive(Clone, Debug)]
pub struct Welcome<M> {
    /// The receiving Ship.
    pub ship: ShipId,
    /// Every Ship playing.
    pub roster: Vec<ShipId>,
    /// Game parameters.
    pub params: Params,
    /// Terrain of every cell.
    pub map: M,
    /// Wind seed (not the game seed).
    pub weather_seed: Seed,
}

// Messages on the four channels. The generic parameters are the Chart's types
// (map, ship view, event, outcome, rejection); see the `ToShip` alias below.
// They derive only `Debug` because `TurnToken` is neither `Clone` nor printable.
/// Admiralty → Ship.
#[non_exhaustive]
#[derive(Debug)]
pub enum AdmiraltyToShip<M, V, E, O, R> {
    /// Before round one.
    Welcome(Welcome<M>),
    /// The round is open until the deadline.
    RoundOpen {
        /// Round.
        round: Round,
        /// Milliseconds from receipt.
        deadline_ms: u32,
        /// What the Ship sees.
        view: V,
        /// To return in `Submit`.
        token: TurnToken,
    },
    /// The round was resolved.
    RoundResult {
        /// Round.
        round: Round,
        /// What the Ship sees now.
        view: V,
        /// Events addressed to this Ship.
        events: Vec<E>,
        /// Letters for this Ship.
        inbox: Vec<Delivered>,
    },
    /// Last message a Ship receives.
    GameOver {
        /// Round.
        round: Round,
        /// Why.
        reason: EndReason,
        /// Result, if any.
        outcome: Option<O>,
    },
    /// Submission refused; the Ship played `Hold`.
    Rejected {
        /// Round.
        round: Round,
        /// Why.
        reason: R,
    },
}

/// Ship → Admiralty.
#[non_exhaustive]
#[derive(Debug)]
pub enum ShipToAdmiralty {
    /// One action plus letters.
    Submit {
        /// Round answered.
        round: Round,
        /// Token of that round.
        token: TurnToken,
        /// The action.
        action: Action,
        /// Letters to other Ships.
        outbox: Vec<Letter>,
    },
}

/// Cartographer → Admiralty. Privileged: no Ship has this channel.
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CartographerToAdmiralty {
    /// Stop before the next round.
    Pause,
    /// Continue.
    Resume,
    /// Play one round, then pause.
    Step,
    /// Change mode from the next round.
    SetMode {
        /// New mode.
        mode: TurnMode,
    },
    /// Change deadline from the next round.
    SetDeadline {
        /// Milliseconds.
        deadline_ms: u32,
    },
    /// Make this Ship play `Hold` now.
    ExpireTurn {
        /// The Ship.
        ship: ShipId,
    },
    /// Send the full state now.
    Dump,
}

/// Admiralty → Cartographer.
#[non_exhaustive]
#[derive(Debug)]
pub enum AdmiraltyToCartographer<S, E> {
    /// Full state, every round and on `Dump`.
    State {
        /// Round.
        round: Round,
        /// Everything.
        state: S,
        /// Every event of the round.
        events: Vec<E>,
        /// Current mode.
        mode: TurnMode,
    },
}

// The Chart decides who may know each event (Protocol §8). `BTreeSet` keeps the
// recipients ordered, so delivery is deterministic.
/// An event and its recipients.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Report<E> {
    /// Recipients.
    pub to: BTreeSet<ShipId>,
    /// What happened.
    pub event: E,
}

// `Rejection` belongs to the Chart, but the Admiralty must refuse on its own
// for things the Chart never sees.
/// Rejections the Admiralty itself must be able to build.
pub trait AdmiraltyRejections {
    /// The submission names a round that is not open.
    fn wrong_round(open: Round) -> Self;
    /// The token is not this round's.
    fn stale_token() -> Self;
    /// Too many letters, clues or characters.
    fn too_much_mail() -> Self;
}

// The Chart's interface (Protocol §8). Associated types are the ones the WG has not
// fixed. `apply` takes only a `ValidatedAction`, which only `validate` can build,
// so an unvalidated action can never be applied. `Send + 'static` because these
// values cross threads (transport, part 4).
/// The game world, as seen by the Admiralty.
pub trait Chart: Sized {
    /// Proof that an action was validated.
    type ValidatedAction: Debug;
    /// Something that happened.
    type Event: Clone + Debug + Send + 'static;
    /// What a Ship sees.
    type ShipView: Clone + Debug + Send + 'static;
    /// What a spectator sees.
    type SpectatorView: Debug + Send + 'static;
    /// Result of a game.
    type Outcome: Clone + Debug + Send + 'static;
    /// Why an action is refused.
    type Rejection: AdmiraltyRejections + Clone + Debug + Send + 'static;
    /// Why generation failed.
    type GenError: Debug;
    /// The concrete map, copied into every `Welcome`.
    type Map: Map + Clone + Debug + Send + 'static;

    /// Builds the world.
    ///
    /// # Errors
    /// Parameters refused, or generation failed.
    fn generate(seed: Seed, params: &Params) -> Result<Self, Self::GenError>;
    /// Checks an action without changing anything.
    ///
    /// # Errors
    /// The action is illegal now.
    fn validate(&self, ship: ShipId, action: &Action) -> Result<Self::ValidatedAction, Self::Rejection>;
    /// Applies a validated action.
    fn apply(&mut self, action: Self::ValidatedAction) -> Vec<Report<Self::Event>>;
    /// Ends the round.
    fn advance_round(&mut self) -> Vec<Report<Self::Event>>;
    /// What `ship` sees, `None` once sunk.
    fn view_for(&self, ship: ShipId) -> Option<Self::ShipView>;
    /// Everything.
    fn spectator_view(&self) -> Self::SpectatorView;
    /// `Some` once the game is over.
    fn outcome(&self) -> Option<Self::Outcome>;
    /// Parameters.
    fn params(&self) -> Params;
    /// Map.
    fn map(&self) -> &Self::Map;
    /// Wind seed.
    fn weather_seed(&self) -> Seed;
    /// Current round.
    fn round(&self) -> Round;
}

/// Admiralty → Ship messages for Chart `C`.
pub type ToShip<C> = AdmiraltyToShip<
    <C as Chart>::Map,
    <C as Chart>::ShipView,
    <C as Chart>::Event,
    <C as Chart>::Outcome,
    <C as Chart>::Rejection,
>;

/// Admiralty → Cartographer messages for Chart `C`.
pub type ToCartographer<C> = AdmiraltyToCartographer<<C as Chart>::SpectatorView, <C as Chart>::Event>;

// `chars().nth(MAX_CHARS)` counts characters, not bytes, and stops at the first extra one.
/// Whether an outbox respects the mail limits.
#[must_use]
pub fn mail_within_limits(outbox: &[Letter]) -> bool {
    outbox.len() <= MAX_LETTERS
        && outbox
            .iter()
            .all(|l| l.clues.len() <= MAX_CLUES && l.text.chars().nth(MAX_CHARS).is_none())
}
