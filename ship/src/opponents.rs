#![allow(dead_code)]

use crate::diplomacy::AllianceAdvice;
use crate::opponents::Status::Sunk;
use crate::world::{
    CombatEvent, DiplomacyEvent, IslandEvent, Observation, ObservationEvent, ShotOutcome, TreasureEvent,
};
use crate::world::{GameSnapshot, StaticWorld};
use geometry::Cell;
use shared::{IslandId, Round, ShipId};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, PartialEq, Eq)]
enum Status {
    Afloat,
    Sunk(Round),
    Unknown,
}
impl Default for Status {
    fn default() -> Self {
        Status::Unknown
    }
}

#[derive(Debug, PartialEq, Eq, Default)]
enum Presence {
    Visible {
        position: Cell,
        round: Round,
    },
    LastSeen {
        position: Cell,
        round: Round,
    },
    #[default]
    NeverSeen,
}

#[derive(Debug)]
struct OpponentInfo {
    id: ShipId,
    presence: Presence,
    status: Status,
    allied_with: Option<ShipId>,
    hits_by_us: u32,
    shot_us: Option<Round>,
    declared: Vec<(Round, Cell)>,
    islands_seen_at: BTreeSet<IslandId>,
}
//Per ora lasciamo fuori hull e moored_at, che aggiungeremo quando avremo Observed<T>
impl OpponentInfo {
    fn new(id: ShipId) -> Self {
        Self {
            id,
            presence: Presence::default(),
            status: Status::default(),
            allied_with: None,
            hits_by_us: 0,
            shot_us: None,
            declared: Vec::new(),
            islands_seen_at: BTreeSet::new(),
        }
    }

    fn observe(&mut self, position: Cell, round: Round) {
        if self.is_sunk() {
            return;
        }
        self.presence = Presence::Visible { position, round };
        self.status = Status::Afloat;
    }
    //Corretto per la versione base
    fn mark_sunk(&mut self, round: Round) {
        self.status = Status::Sunk(round);
        self.lose_sight();
        self.allied_with = None;
    }

    fn is_sunk(&self) -> bool {
        matches!(self.status, Status::Sunk(_))
    }
    fn lose_sight(&mut self) {
        if let Presence::Visible { position, round } = self.presence {
            self.presence = Presence::LastSeen { position, round };
        }
    }
    fn register_attack(&mut self, round: Round) {
        self.shot_us = Some(round);
    }

    fn register_hit(&mut self) {
        self.hits_by_us = self.hits_by_us + 1;
    }
    fn set_ally(&mut self, ally: ShipId) {
        self.allied_with = Some(ally);
    }

    fn remove_ally(&mut self) {
        self.allied_with = None;
    }
    fn register_island_visit(&mut self, island: IslandId) {
        self.islands_seen_at.insert(island);
    }
    fn register_declaration(&mut self, round: Round, cell: Cell) {
        self.declared.push((round, cell));
    }
}

#[derive(Debug)]
pub(crate) struct OpponentMemory {
    opponents: BTreeMap<ShipId, OpponentInfo>,
}

impl OpponentMemory {
    pub(crate) fn new() -> Self {
        Self {
            opponents: BTreeMap::new(),
        }
    }

    fn register_opponent(&mut self, id: ShipId) {
        if !self.opponents.contains_key(&id) {
            let opponent = OpponentInfo::new(id);
            self.opponents.insert(id, opponent);
        }
    }

    fn get_opponent(&self, id: ShipId) -> Option<&OpponentInfo> {
        self.opponents.get(&id)
    }

    fn get_opponent_mut(&mut self, id: ShipId) -> Option<&mut OpponentInfo> {
        self.opponents.get_mut(&id)
    }

    pub(crate) fn initialize_roster(&mut self, world: &StaticWorld) {
        for i in world.roster() {
            if *i != world.id() {
                self.register_opponent(*i);
            }
        }
    }
    pub(crate) fn update_visibility(&mut self, snapshot: &GameSnapshot) {
        for opponent in self.opponents.values_mut() {
            if let Some(ship) = snapshot.visible_ship(opponent.id) {
                opponent.observe(ship.position(), snapshot.round());
            } else {
                opponent.lose_sight();
            }
        }
    }
    pub(crate) fn process_observation(&mut self, observation: &Observation) {
        if let ObservationEvent::Combat(event) = &observation.observation_event {
            match event {
                CombatEvent::ShotAtUs { attacker } => {
                    if let Some(opponent) = self.get_opponent_mut(*attacker) {
                        opponent.register_attack(observation.round);
                    }
                }

                CombatEvent::Sunk { ship, .. } => {
                    if let Some(opponent) = self.get_opponent_mut(*ship) {
                        opponent.mark_sunk(observation.round);
                    }
                }
                CombatEvent::ShotResult { target, outcome } => {
                    if let Some(opponent) = self.get_opponent_mut(*target) {
                        match outcome {
                            ShotOutcome::Miss => {}

                            ShotOutcome::Hit { .. } => {
                                opponent.register_hit();
                            }

                            ShotOutcome::Kill => {
                                opponent.register_hit();
                                opponent.mark_sunk(observation.round);
                            }
                        }
                    }
                }

                _ => {}
            }
        }
        if let ObservationEvent::Diplomacy(event) = &observation.observation_event {
            self.process_diplomacy(event);
        }
        if let ObservationEvent::Island(event) = &observation.observation_event {
            self.process_island(event);
        }

        if let ObservationEvent::Treasure(event) = &observation.observation_event {
            self.process_treasure(event, observation.round);
        }
    }
    fn process_diplomacy(&mut self, event: &DiplomacyEvent) {
        match event {
            DiplomacyEvent::AllianceFormed { first, second } => {
                if let Some(opponent) = self.get_opponent_mut(*first) {
                    opponent.set_ally(*second);
                }
                if let Some(opponent) = self.get_opponent_mut(*second) {
                    opponent.set_ally(*first);
                }
            }

            DiplomacyEvent::AllianceBroken { first, second } => {
                if let Some(opponent) = self.get_opponent_mut(*first) {
                    opponent.remove_ally();
                }
                if let Some(opponent) = self.get_opponent_mut(*second) {
                    opponent.remove_ally();
                }
            }

            _ => {}
        }
    }
    fn process_island(&mut self, event: &IslandEvent) {
        if let IslandEvent::Moored { ship, island } = event {
            if let Some(opponent) = self.get_opponent_mut(*ship) {
                opponent.register_island_visit(*island);
            }
        }
    }
    fn process_treasure(&mut self, event: &TreasureEvent, round: Round) {
        if let TreasureEvent::Declared {
            declaring_ship,
            declared_cell,
        } = event
        {
            if let Some(opponent) = self.get_opponent_mut(*declaring_ship) {
                opponent.register_declaration(round, *declared_cell);
            }
        }
    }
}
