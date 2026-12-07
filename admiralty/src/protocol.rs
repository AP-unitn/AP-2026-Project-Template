//! The messages and the `Chart` interface of the Protocol, as the Admiralty needs them.
//!
//! **Provisional.** At the pinned common-code revision the WG crates
//! `messages` and `views` are still empty, so these types live here for now.
//! The types the WG has not settled are left to the Chart as associated types.
//! When the WG merges `messages`, this module is replaced by re-exports.
use std::collections::BTreeSet;
use std::fmt::Debug;

use common::clues::Clue;
use common::geometry::{Cell, Map};
use common::shared::{IslandId, Params, Round, Seed, ShipId, TurnToken};

/// Letters a submission may carry (Protocol §11.1).
pub const MAX_LETTERS: usize = 3;
/// Clues a letter may carry.
pub const MAX_CLUES: usize = 4;
/// Characters (not bytes) a letter's text may carry.
pub const MAX_CHARS: usize = 256;

/// One action per Ship per round (Protocol §7.1).
#[non_exhaustive]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Action {
    /// Sail to a neighbouring cell.
    Move {
        /// The neighbouring cell.
        to: Cell,
    },
    /// Moor at an adjacent Island.
    Moor {
        /// The Island.
        island: IslandId,
    },
    /// Ask the Island the Ship is moored at for its clue.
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
    /// Declare that the Treasure is in the Ship's own cell.
    Declare,
    /// Do nothing. Also what a late, rejected or silent Ship plays.
    Hold,
}

/// What a Ship sends to another, through the Admiralty.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Letter {
    /// Recipient.
    pub to: ShipId,
    /// Need not be clues the sender holds.
    pub clues: Vec<Clue>,
    /// Free text, read only by the recipient.
    pub text: String,
}

/// What a Ship receives. `from` is stamped by the Admiralty, never by the sender.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Delivered {
    /// Round the letter was sent in.
    pub round: Round,
    /// The clues, as sent.
    pub clues: Vec<Clue>,
    /// The text, as sent.
    pub text: String,
    /// The endpoint it arrived on.
    pub from: ShipId,
}

/// Scheduling mode. Never told to a Ship.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum TurnMode {
    /// The round is opened for one Ship at a time, in the conflict order.
    Sequential,
    /// The round is opened for every Ship at once.
    Simultaneous,
}

/// Why a game is over for a Ship.
#[non_exhaustive]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum EndReason {
    /// This Ship sank.
    Sunk,
    /// Somebody declared the Treasure correctly.
    Declared,
    /// The round limit was reached.
    RoundCap,
}

/// The first message a Ship receives.
#[derive(Clone, Debug)]
pub struct Welcome<M> {
    /// The receiving Ship.
    pub ship: ShipId,
    /// Everybody playing.
    pub roster: Vec<ShipId>,
    /// Every numeric rule of this game.
    pub params: Params,
    /// The terrain of every cell.
    pub map: M,
    /// Seeds the wind. Not the game seed.
    pub weather_seed: Seed,
}

/// Admiralty → Ship.
#[non_exhaustive]
#[derive(Debug)]
pub enum AdmiraltyToShip<M, V, E, O, R> {
    /// Before round one.
    Welcome(Welcome<M>),
    /// The round is open; answer before the deadline.
    RoundOpen {
        /// The round.
        round: Round,
        /// Milliseconds from receipt.
        deadline_ms: u32,
        /// What the Ship can see.
        view: V,
        /// To be returned in `Submit`.
        token: TurnToken,
    },
    /// After the round is resolved.
    RoundResult {
        /// The round.
        round: Round,
        /// What the Ship can see now.
        view: V,
        /// The events the Chart addressed to this Ship.
        events: Vec<E>,
        /// Letters for this Ship.
        inbox: Vec<Delivered>,
    },
    /// The last message a Ship ever receives.
    GameOver {
        /// The round.
        round: Round,
        /// Why.
        reason: EndReason,
        /// The result, if there is one to tell.
        outcome: Option<O>,
    },
    /// The submission was refused; the Ship played `Hold`.
    Rejected {
        /// The round.
        round: Round,
        /// Why.
        reason: R,
    },
}

/// Ship → Admiralty.
#[non_exhaustive]
#[derive(Debug)]
pub enum ShipToAdmiralty {
    /// Exactly one action, plus anything to say.
    Submit {
        /// The round being answered.
        round: Round,
        /// The token of that round.
        token: TurnToken,
        /// The action.
        action: Action,
        /// Letters to other Ships.
        outbox: Vec<Letter>,
    },
}

/// Cartographer → Admiralty. Privileged: no Ship can send these.
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CartographerToAdmiralty {
    /// Stop before the next round.
    Pause,
    /// Continue.
    Resume,
    /// Play exactly one round, then pause.
    Step,
    /// Change the mode from the next round.
    SetMode {
        /// The new mode.
        mode: TurnMode,
    },
    /// Change the deadline from the next round.
    SetDeadline {
        /// Milliseconds.
        deadline_ms: u32,
    },
    /// Treat this Ship as having played `Hold`, now.
    ExpireTurn {
        /// The Ship.
        ship: ShipId,
    },
    /// Send the full state now.
    Dump,
}

/// Admiralty → Cartographer: the complete state.
#[non_exhaustive]
#[derive(Debug)]
pub enum AdmiraltyToCartographer<S, E> {
    /// Sent every round, and on `Dump`.
    State {
        /// The round.
        round: Round,
        /// Everything.
        state: S,
        /// Every event of the round.
        events: Vec<E>,
        /// Which schedule is running.
        mode: TurnMode,
    },
}

/// An event and the Ships allowed to know it (Protocol §8).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Report<E> {
    /// Recipients, decided by the Chart.
    pub to: BTreeSet<ShipId>,
    /// What happened.
    pub event: E,
}

/// The three rejections the Admiralty itself must be able to express.
pub trait AdmiraltyRejections {
    /// The submission names a round that is not open.
    fn wrong_round(open: Round) -> Self;
    /// The token is not the one issued for this round.
    fn stale_token() -> Self;
    /// Too many letters, clues or characters.
    fn too_much_mail() -> Self;
}

/// The Chart's interface (Protocol §8), with the undecided types left open.
pub trait Chart: Sized {
    /// Only `validate` can make one.
    type ValidatedAction: Debug;
    /// What a Ship is told happened.
    type Event: Clone + Debug + Send + 'static;
    /// What a Ship can see.
    type ShipView: Clone + Debug + Send + 'static;
    /// What a spectator sees.
    type SpectatorView: Debug + Send + 'static;
    /// The result of a game.
    type Outcome: Clone + Debug + Send + 'static;
    /// Why an action is refused.
    type Rejection: AdmiraltyRejections + Clone + Debug + Send + 'static;
    /// Why `generate` failed.
    type GenError: Debug;
    /// The concrete map, copied into every `Welcome`.
    type Map: Map + Clone + Debug + Send + 'static;

    /// Builds the world.
    ///
    /// # Errors
    /// Parameters refused, or generation ran out of attempts.
    fn generate(seed: Seed, params: &Params) -> Result<Self, Self::GenError>;
    /// Decides whether an action is legal. Never mutates.
    ///
    /// # Errors
    /// The action is illegal now.
    fn validate(&self, ship: ShipId, action: &Action) -> Result<Self::ValidatedAction, Self::Rejection>;
    /// Applies an already validated action. Cannot fail.
    fn apply(&mut self, action: Self::ValidatedAction) -> Vec<Report<Self::Event>>;
    /// End of round: round + 1, Islands' turn, end check.
    fn advance_round(&mut self) -> Vec<Report<Self::Event>>;
    /// What `ship` may see, `None` once it has sunk.
    fn view_for(&self, ship: ShipId) -> Option<Self::ShipView>;
    /// Everything.
    fn spectator_view(&self) -> Self::SpectatorView;
    /// `Some` once the game is over.
    fn outcome(&self) -> Option<Self::Outcome>;
    /// The parameters.
    fn params(&self) -> Params;
    /// The map.
    fn map(&self) -> &Self::Map;
    /// The seed of the wind.
    fn weather_seed(&self) -> Seed;
    /// The current round.
    fn round(&self) -> Round;
}

/// Message types for a given Chart.
pub type ToShip<C> = AdmiraltyToShip<
    <C as Chart>::Map,
    <C as Chart>::ShipView,
    <C as Chart>::Event,
    <C as Chart>::Outcome,
    <C as Chart>::Rejection,
>;

/// Cartographer message type for a given Chart.
pub type ToCartographer<C> = AdmiraltyToCartographer<<C as Chart>::SpectatorView, <C as Chart>::Event>;

/// Whether an outbox respects the limits, counting characters, not bytes.
#[must_use]
pub fn mail_within_limits(outbox: &[Letter]) -> bool {
    outbox.len() <= MAX_LETTERS
        && outbox
            .iter()
            .all(|l| l.clues.len() <= MAX_CLUES && l.text.chars().nth(MAX_CHARS).is_none())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn letter(clues: usize, text: &str) -> Letter {
        let clue = Clue::Within {
            centre: Cell { q: 0, r: 0 },
            radius: 1,
        };
        Letter {
            to: ShipId(1),
            clues: vec![clue; clues],
            text: text.to_owned(),
        }
    }

    #[test]
    fn limits_are_inclusive() {
        let full = vec![letter(MAX_CLUES, &"a".repeat(MAX_CHARS)); MAX_LETTERS];
        assert!(mail_within_limits(&full));
        assert!(mail_within_limits(&[]));
    }

    #[test]
    fn one_over_any_limit_is_refused() {
        assert!(!mail_within_limits(&vec![letter(0, ""); MAX_LETTERS + 1]));
        assert!(!mail_within_limits(&[letter(MAX_CLUES + 1, "")]));
        assert!(!mail_within_limits(&[letter(0, &"a".repeat(MAX_CHARS + 1))]));
    }

    #[test]
    fn text_is_counted_in_characters_not_bytes() {
        // 'è' is 2 bytes in UTF-8: 256 of them are 512 bytes but 256 characters.
        assert!(mail_within_limits(&[letter(0, &"è".repeat(MAX_CHARS))]));
    }
}
