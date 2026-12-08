use crate::brain::Brain;
use crate::memory::{Expectation, ExpectationKind, ShipMemory, update_memory};
use crate::mock_messages_crate::{AdmiraltyToShip, ShipToAdmiralty};
use crate::world::{
    GameSnapshot, Observation, ObservationEvent, StaticWorld, SystemEvent, adapt_round_open, adapt_round_result,
    adapt_welcome,
};
use crossbeam_channel::{Receiver, SendTimeoutError, Sender};
use geometry::Cell;
use shared::{IslandId, Round, ShipId};
use std::time::{Duration, Instant};

#[non_exhaustive]
#[derive(Copy, Clone, PartialEq, Eq, Debug)] // proposed
pub enum Action {
    Move { to: Cell },
    Moor { island: IslandId },
    AskClue,
    Bombard { target: ShipId },
    ProposeAlliance { to: ShipId },
    AcceptAlliance { proposer: ShipId },
    BreakAlliance,
    Declare,
    Hold,
}

#[derive(Debug, PartialEq, Eq)]
enum AgentState {
    AwaitingWelcome,
    Ready,
    AwaitingResult,
    Terminated,
}

/// Coordinates the Ship subsystems.
#[derive(Debug)]
pub struct ShipAgent {
    world: Option<StaticWorld>,
    memory: ShipMemory,
    brain: Brain,
    state: AgentState,
    last_submitted_round: Option<Round>,
    latest_observations: Option<(Round, Vec<Observation>)>,
    pending_rejection: Option<Observation>,
    receiver: Receiver<AdmiraltyToShip>,
    sender: Sender<ShipToAdmiralty>,
    last_opened_round: Option<Round>,
}

impl ShipAgent {
    /// Creates a new Ship.
    #[must_use]
    pub fn new(receiver: Receiver<AdmiraltyToShip>, sender: Sender<ShipToAdmiralty>) -> Self {
        Self {
            world: None,
            memory: ShipMemory::new(),
            brain: Brain::default(),
            state: AgentState::AwaitingWelcome,
            last_submitted_round: None,
            latest_observations: None,
            pending_rejection: None,
            sender,
            receiver,
            last_opened_round: None,
        }
    }

    pub(crate) fn initialize_world(&mut self, world: StaticWorld) -> bool {
        if self.state == AgentState::AwaitingWelcome {
            self.world = Some(world);
            self.state = AgentState::Ready;
            true
        } else {
            false
        }
    }

    fn can_submit_round(&self, round: Round) -> bool {
        if self.state != AgentState::Ready || self.world.is_none() || round == 0 {
            return false;
        }

        match self.last_opened_round {
            Some(last) => round > last,
            None => true,
        }
    }

    pub(crate) fn plan_round(&mut self, snapshot: &GameSnapshot) -> Option<Action> {
        if !self.can_submit_round(snapshot.round()) {
            return None;
        }

        let world = self.world.as_ref()?;

        let obs = match self.latest_observations.take() {
            Some((round, observations)) if round == snapshot.round() - 1 => observations,
            _ => Vec::new(),
        };

        let mem = std::mem::replace(&mut self.memory, ShipMemory::new());

        self.memory = update_memory(snapshot, obs.as_slice(), mem, world.id());

        // Evaluate subsystems.
        // TODO

        // Invoke Brain.
        // TODO

        Some(Action::Hold)
    }

    fn record_submission(&mut self, action: Action, game_snapshot: &GameSnapshot) -> bool {
        if !self.can_submit_round(game_snapshot.round()) {
            false
        } else {
            self.state = AgentState::AwaitingResult;
            self.last_submitted_round = Some(game_snapshot.round());
            self.last_opened_round = Some(game_snapshot.round());
            self.memory.record_action(game_snapshot.round(), action);
            if let Some(expectation) = Self::build_expectation(action, game_snapshot) {
                self.memory.record_expectation(expectation);
            }
            true
        }
    }

    fn can_accept_result(&self, round: Round) -> bool {
        self.state == AgentState::AwaitingResult
            && self.last_opened_round == Some(round)
            && self.latest_observations.is_none()
    }

    fn record_missed_submission(&mut self, round: Round) -> bool {
        if !self.can_submit_round(round) {
            return false;
        }

        self.last_opened_round = Some(round);
        self.state = AgentState::AwaitingResult;

        true
    }

    fn handle_round_result(&mut self, round: Round, mut observations: Vec<Observation>) -> bool {
        if !self.can_accept_result(round) {
            return false;
        }

        if let Some(obs) = self.pending_rejection.take() {
            observations.push(obs);
        }

        self.latest_observations = Some((round, observations));
        self.state = AgentState::Ready;
        true
    }

    fn build_expectation(action: Action, snapshot: &GameSnapshot) -> Option<Expectation> {
        let kind = match action {
            Action::Move { to } => ExpectationKind::Move {
                destination: to,
                starting_point: snapshot.me().position(),
            },

            Action::Moor { island } => ExpectationKind::Moor { island_id: island },

            Action::AskClue => ExpectationKind::AskClue {
                island_id: snapshot.me().moored_at()?,
            },

            Action::Bombard { target } => ExpectationKind::Bombard { ship_id: target },

            Action::ProposeAlliance { to } => ExpectationKind::ProposeAlliance { ship_id: to },

            Action::AcceptAlliance { proposer } => ExpectationKind::AcceptAlliance { ship_id: proposer },

            Action::BreakAlliance => ExpectationKind::BreakAlliance {
                ship_id: snapshot.me().ally()?,
            },

            Action::Declare => ExpectationKind::Declare {
                cell: snapshot.me().position(),
            },

            Action::Hold => return None,
        };

        Some(Expectation::new(snapshot.round(), kind))
    }

    fn handle_rejected(&mut self, round: Round) -> bool {
        if self.state != AgentState::AwaitingResult
            || self.last_submitted_round != Some(round)
            || self.pending_rejection.is_some()
            || self.last_opened_round != Some(round)
        {
            return false;
        }

        let obs = Observation {
            round,
            observation_event: ObservationEvent::System(SystemEvent::ActionRejected),
        };

        self.pending_rejection = Some(obs);
        true
    }

    fn terminate(&mut self) {
        self.state = AgentState::Terminated;
        self.latest_observations = None;
        self.pending_rejection = None;
    }

    pub fn run(mut self) {
        while self.state != AgentState::Terminated {
            let message = match self.receiver.recv() {
                Ok(msg) => msg,
                Err(_) => {
                    self.terminate();
                    break;
                }
            };

            match message {
                AdmiraltyToShip::Welcome(welcome) => {
                    let world = adapt_welcome(welcome);
                    self.initialize_world(world);
                }

                AdmiraltyToShip::RoundOpen {
                    round,
                    deadline_ms,
                    view,
                    token,
                } => {
                    let started_at = Instant::now();

                    let snapshot = adapt_round_open(round, deadline_ms, view);

                    let Some(action) = self.plan_round(&snapshot) else {
                        continue;
                    };

                    let submission = ShipToAdmiralty::Submit {
                        round,
                        token,
                        action,
                        outbox: Vec::new(),
                    };

                    let remaining = Duration::from_millis(u64::from(deadline_ms)).saturating_sub(started_at.elapsed());

                    if remaining.is_zero() {
                        self.record_missed_submission(round);
                        continue;
                    }

                    match self.sender.send_timeout(submission, remaining) {
                        Ok(()) => {
                            self.record_submission(action, &snapshot);
                        }

                        Err(SendTimeoutError::Disconnected(_)) => {
                            self.terminate();
                        }

                        Err(SendTimeoutError::Timeout(_)) => {
                            self.record_missed_submission(round);
                        }
                    }
                }

                AdmiraltyToShip::RoundResult {
                    round,
                    view: _,
                    events,
                    inbox,
                } => {
                    let Some(world) = self.world.as_ref() else {
                        continue;
                    };

                    let observations = adapt_round_result(round, events, inbox, world.id());

                    self.handle_round_result(round, observations);
                }

                AdmiraltyToShip::Rejected { round, reason: _ } => {
                    self.handle_rejected(round);
                }

                AdmiraltyToShip::GameOver { .. } => {
                    self.terminate();
                }
            }
        }
    }
}
