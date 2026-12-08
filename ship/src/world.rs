//! Internal world data used by the Ship.
//!
//! Protocol messages will be converted into these types once their APIs are available.

// TODO: Remove this attribute once the world model is integrated
// with memory, brain and protocol adapters.
#![expect(dead_code)]

use crate::{
    mock_messages_crate::{Delivered, Event, ShipView, Welcome},
    routing::island_footprints,
};
use clue::Clue;
use geometry::{Cell, DefaultMap, Direction};
use islandtrait::island::{HistoryResponse, RepairHullResponse};
use shared::{IslandId, Params, Round, Seed, ShipId};
use std::collections::HashMap;

/// Data received at the beginning of a game and unchanged between rounds.
#[derive(Debug)]
pub(crate) struct StaticWorld {
    id: ShipId,
    roster: Vec<ShipId>,
    params: Params,
    map: DefaultMap,
    weather_seed: Seed,
    islands: HashMap<IslandId, Vec<Cell>>,
}

impl StaticWorld {
    pub(crate) fn new(id: ShipId, roster: Vec<ShipId>, params: Params, map: DefaultMap, weather_seed: Seed) -> Self {
        let islands = island_footprints(&map);
        Self {
            id,
            roster,
            params,
            map,
            weather_seed,
            islands,
        }
    }

    pub(crate) fn id(&self) -> ShipId {
        self.id
    }

    pub(crate) fn roster(&self) -> &[ShipId] {
        &self.roster
    }

    pub(crate) fn params(&self) -> &Params {
        &self.params
    }

    pub(crate) fn map(&self) -> &DefaultMap {
        &self.map
    }

    pub(crate) fn weather_seed(&self) -> Seed {
        self.weather_seed
    }

    /// Returns the cells of every island, grouped by island.
    ///
    /// Computed once from the map when the world is built.
    pub(crate) fn islands(&self) -> &HashMap<IslandId, Vec<Cell>> {
        &self.islands
    }

    /// Checks the public roster, not the current visibility of a ship.
    pub(crate) fn contains_ship(&self, id: ShipId) -> bool {
        self.roster.contains(&id)
    }

    // TODO: Add from_welcome(Welcome) when the official message is available.
}

pub(crate) fn adapt_welcome(welcome: Welcome) -> StaticWorld {
    StaticWorld::new(
        welcome.ship,
        welcome.roster,
        welcome.params,
        welcome.map,
        welcome.weather_seed,
    )
}

pub(crate) fn adapt_round_result(
    round: Round,
    events: Vec<Event>,
    inbox: Vec<Delivered>,
    my_id: ShipId,
) -> Vec<Observation> {
    let mut observations: Vec<Observation> = events
        .into_iter()
        .map(|event| Observation {
            round,
            observation_event: event,
        })
        .collect();

    observations.extend(inbox.into_iter().map(|message| Observation {
        round: message.round,
        observation_event: ObservationEvent::Communication(CommunicationEvent::MessageReceived {
            sender: message.from,
            receiver: my_id,
            content: message.text,
            clues: message.clues,
            round: message.round,
        }),
    }));

    observations
}

pub(crate) fn adapt_round_open(round: Round, deadline_ms: u32, view: ShipView) -> GameSnapshot {
    GameSnapshot::new(
        round,
        deadline_ms,
        view.me,
        view.visible_ships,
        view.visible_islands,
        view.wind,
    )
}

/// Information currently visible to our Ship in a single round.
/// Past observations belong in `ShipMemory`, not here.
#[derive(Debug)]
pub(crate) struct GameSnapshot {
    round: Round,
    deadline_ms: u32,
    me: OwnState,
    visible_ships: Vec<SeenShip>,
    visible_islands: Vec<IslandId>,
    wind: Direction,
}

impl GameSnapshot {
    /// Constructs a snapshot from already extracted round data.
    pub(crate) fn new(
        round: Round,
        deadline_ms: u32,
        me: OwnState,
        visible_ships: Vec<SeenShip>,
        visible_islands: Vec<IslandId>,
        wind: Direction,
    ) -> Self {
        Self {
            round,
            deadline_ms,
            me,
            visible_ships,
            visible_islands,
            wind,
        }
    }

    pub(crate) fn round(&self) -> Round {
        self.round
    }

    pub(crate) fn deadline_ms(&self) -> u32 {
        self.deadline_ms
    }

    pub(crate) fn me(&self) -> &OwnState {
        &self.me
    }

    pub(crate) fn visible_ships(&self) -> &[SeenShip] {
        &self.visible_ships
    }

    pub(crate) fn visible_islands(&self) -> &[IslandId] {
        &self.visible_islands
    }

    pub(crate) fn wind(&self) -> Direction {
        self.wind
    }

    /// Returns only ships visible in this snapshot (not last-seen ships).
    pub(crate) fn visible_ship(&self, id: ShipId) -> Option<&SeenShip> {
        self.visible_ships.iter().find(|ship| ship.id == id)
    }

    pub(crate) fn is_ship_visible(&self, id: ShipId) -> bool {
        self.visible_ship(id).is_some()
    }

    pub(crate) fn is_island_visible(&self, id: IslandId) -> bool {
        self.visible_islands.contains(&id)
    }
}

/// Current known state of our own Ship.
#[derive(Debug)]
pub(crate) struct OwnState {
    position: Cell,
    hull: u32,
    ally: Option<ShipId>,
    moored_at: Option<IslandId>,
    // TODO: Add owned clues when the ShipView contract is available.
}

impl OwnState {
    pub(crate) fn position(&self) -> Cell {
        self.position
    }

    pub(crate) fn hull(&self) -> u32 {
        self.hull
    }

    pub(crate) fn ally(&self) -> Option<ShipId> {
        self.ally
    }

    pub(crate) fn moored_at(&self) -> Option<IslandId> {
        self.moored_at
    }
}

/// An opponent visible in the current round.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct SeenShip {
    id: ShipId,
    position: Cell,
}

impl SeenShip {
    pub(crate) fn id(&self) -> ShipId {
        self.id
    }

    pub(crate) fn position(&self) -> Cell {
        self.position
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Observation {
    pub(crate) round: Round,
    pub(crate) observation_event: ObservationEvent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ObservationEvent {
    Diplomacy(DiplomacyEvent),
    Combat(CombatEvent),
    Navigation(NavigationEvent),
    Island(IslandEvent),
    Treasure(TreasureEvent),
    System(SystemEvent),
    Communication(CommunicationEvent),
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SystemEvent {
    ActionRejected,
    GameOver,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CommunicationEvent {
    MessageReceived {
        sender: ShipId,
        receiver: ShipId,
        content: String,
        clues: Vec<Clue>,
        round: Round,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum IslandEvent {
    Moored {
        ship: ShipId,
        island: IslandId,
    },
    Unmoored {
        ship: ShipId,
        island: IslandId,
    },
    ClueReceived {
        island: IslandId,
        clue: Clue,
    },
    ClueRefused {
        island: IslandId,
    },
    WaitingForClue {
        rounds: u32,
        island: IslandId,
    },
    IslandOffersNothingMore {
        island: IslandId,
    },
    RepairService {
        hp_gained: RepairHullResponse,
        island: IslandId,
    },
    HistoryService {
        island: IslandId,
        response: HistoryResponse,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TreasureEvent {
    Declared {
        declaring_ship: ShipId,
        declared_cell: Cell,
    },
    TreasureFound {
        winner: ShipId,
        treasure_at: Cell,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum NavigationEvent {
    Moved {
        ship: ShipId,
        from: Option<Cell>,
        to: Option<Cell>,
    },
    RockStruck {
        ship: ShipId,
        sunk: bool,
    },
}

#[expect(clippy::enum_variant_names)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DiplomacyEvent {
    AllianceProposed { from: ShipId, to: ShipId },
    AllianceFormed { first: ShipId, second: ShipId },
    AllianceBroken { first: ShipId, second: ShipId },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CombatEvent {
    ShotAtUs {
        attacker: ShipId,
    },
    ShotResult {
        target: ShipId,
        outcome: ShotOutcome,
    },
    BombardmentObserved {
        attacker: ShipId,
        victim: ShipId,
        outcome: ObservedResult,
    },
    Sunk {
        ship: ShipId,
        cause: CauseOfSinking,
    },
    CluesInheritedThroughKill {
        from: ShipId,
        clues: Vec<Clue>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Copy)]
pub(crate) enum ObservedResult {
    Killed,
    Alive,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Copy)]
pub(crate) enum ShotOutcome {
    Miss,
    Hit { enemy_hull_hp: u32 },
    Kill,
}

#[derive(Debug, Clone, PartialEq, Eq, Copy)]
pub(crate) enum CauseOfSinking {
    Bombardment { attacker: ShipId },
    RockStruck,
    Unknown,
}

// TODO: Add the adapters when RoundOpen, ShipView and Event are available.

/// Test-only helpers, also usable by unit tests in other Ship modules.
#[cfg(test)]
pub(crate) mod test_support {
    use super::*;

    /// Creates `GameSnapshot` values without requiring protocol messages.
    pub(crate) struct SnapshotBuilder {
        round: Round,
        deadline_ms: u32,
        me: OwnState,
        visible_ships: Vec<SeenShip>,
        visible_islands: Vec<IslandId>,
        wind: Direction,
    }

    impl Default for SnapshotBuilder {
        fn default() -> Self {
            // Test values only: do not use these as game-rule defaults.
            Self {
                round: 1,
                deadline_ms: 500,
                me: OwnState {
                    position: Cell { q: 0, r: 0 },
                    hull: 6,
                    ally: None,
                    moored_at: None,
                },
                visible_ships: Vec::new(),
                visible_islands: Vec::new(),
                wind: Direction::West,
            }
        }
    }

    impl SnapshotBuilder {
        pub(crate) fn new() -> Self {
            Self::default()
        }

        pub(crate) fn round(mut self, round: Round) -> Self {
            self.round = round;
            self
        }

        pub(crate) fn deadline_ms(mut self, deadline_ms: u32) -> Self {
            self.deadline_ms = deadline_ms;
            self
        }

        pub(crate) fn hull(mut self, hull: u32) -> Self {
            self.me.hull = hull;
            self
        }

        pub(crate) fn my_position(mut self, position: Cell) -> Self {
            self.me.position = position;
            self
        }

        pub(crate) fn ally(mut self, ally: Option<ShipId>) -> Self {
            self.me.ally = ally;
            self
        }

        pub(crate) fn moored_at(mut self, island: Option<IslandId>) -> Self {
            self.me.moored_at = island;
            self
        }

        pub(crate) fn wind(mut self, wind: Direction) -> Self {
            self.wind = wind;
            self
        }

        pub(crate) fn add_visible_ship(mut self, id: ShipId, position: Cell) -> Self {
            self.visible_ships.push(SeenShip { id, position });
            self
        }

        pub(crate) fn add_visible_island(mut self, id: IslandId) -> Self {
            self.visible_islands.push(id);
            self
        }

        pub(crate) fn build(self) -> GameSnapshot {
            GameSnapshot::new(
                self.round,
                self.deadline_ms,
                self.me,
                self.visible_ships,
                self.visible_islands,
                self.wind,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::test_support::SnapshotBuilder;
    use super::*;
    use geometry::{Map, Terrain};

    /// Small map with clear water, used by `StaticWorld` tests.
    fn test_map() -> DefaultMap {
        let origin = Cell { q: 0, r: 0 };
        DefaultMap::try_new(1, origin.disc(1).map(|cell| (cell, Terrain::Clear))).expect("the test map must be valid")
    }

    fn test_world() -> StaticWorld {
        StaticWorld::new(
            ShipId(2),
            vec![ShipId(1), ShipId(2), ShipId(3)],
            Params::default(),
            test_map(),
            1234,
        )
    }

    /// Explicit constructor fixture, independent from `SnapshotBuilder`.
    fn fixture(round: Round, visible_ships: Vec<SeenShip>, visible_islands: Vec<IslandId>) -> GameSnapshot {
        GameSnapshot::new(
            round,
            1500,
            OwnState {
                position: Cell { q: 0, r: 0 },
                hull: 100,
                ally: None,
                moored_at: None,
            },
            visible_ships,
            visible_islands,
            Direction::East,
        )
    }

    #[test]
    fn static_world_initialization() {
        let world = test_world();

        assert_eq!(world.id(), ShipId(2));
        assert_eq!(world.roster(), &[ShipId(1), ShipId(2), ShipId(3)]);
        assert_eq!(world.weather_seed(), 1234);
        assert_eq!(world.map().radius(), 1);
        assert_eq!(world.map().terrain(Cell { q: 0, r: 0 }), Some(Terrain::Clear));
        // Params is accessed through a shared reference, without copying it.
        let _: &Params = world.params();
    }

    #[test]
    fn contains_ship_works() {
        let world = test_world();

        assert!(world.contains_ship(ShipId(1)));
        assert!(world.contains_ship(ShipId(2)));
        assert!(!world.contains_ship(ShipId(99)));
    }

    #[test]
    fn test_snapshot_creation() {
        let ships = vec![SeenShip {
            id: ShipId(2),
            position: Cell { q: 3, r: -1 },
        }];
        let islands = vec![IslandId(1), IslandId(4)];
        let snapshot = fixture(10, ships, islands);

        assert_eq!(snapshot.round(), 10);
        assert_eq!(snapshot.deadline_ms(), 1500);
        assert_eq!(snapshot.wind(), Direction::East);
        assert_eq!(snapshot.me().position(), Cell { q: 0, r: 0 });
        assert_eq!(snapshot.me().hull(), 100);
        assert_eq!(snapshot.me().ally(), None);
        assert_eq!(snapshot.me().moored_at(), None);
        assert_eq!(snapshot.visible_ships().len(), 1);
        assert_eq!(snapshot.visible_islands(), &[IslandId(1), IslandId(4)]);
    }

    #[test]
    fn test_ship_visibility() {
        let ships = vec![
            SeenShip {
                id: ShipId(2),
                position: Cell { q: 1, r: 0 },
            },
            SeenShip {
                id: ShipId(3),
                position: Cell { q: -2, r: 1 },
            },
        ];
        let snapshot = fixture(10, ships, vec![]);

        assert!(snapshot.is_ship_visible(ShipId(2)));
        assert_eq!(
            snapshot.visible_ship(ShipId(3)).map(SeenShip::position),
            Some(Cell { q: -2, r: 1 })
        );
        assert!(!snapshot.is_ship_visible(ShipId(5)));
        assert!(snapshot.visible_ship(ShipId(5)).is_none());
    }

    #[test]
    fn test_empty_visibility() {
        let snapshot = fixture(10, vec![], vec![]);

        assert!(snapshot.visible_ships().is_empty());
        assert!(snapshot.visible_islands().is_empty());
        assert!(snapshot.visible_ship(ShipId(2)).is_none());
        assert!(!snapshot.is_ship_visible(ShipId(2)));
        assert!(!snapshot.is_island_visible(IslandId(1)));
    }

    #[test]
    fn test_island_visibility() {
        let snapshot = fixture(10, vec![], vec![IslandId(1), IslandId(3)]);

        assert!(snapshot.is_island_visible(IslandId(1)));
        assert!(snapshot.is_island_visible(IslandId(3)));
        assert!(!snapshot.is_island_visible(IslandId(4)));
    }

    #[test]
    fn test_snapshot_independence() {
        let round_10 = fixture(
            10,
            vec![SeenShip {
                id: ShipId(3),
                position: Cell { q: 2, r: -1 },
            }],
            vec![],
        );
        let round_11 = fixture(11, vec![], vec![]);

        assert!(round_10.is_ship_visible(ShipId(3)));
        assert!(!round_11.is_ship_visible(ShipId(3)));
        assert_eq!(round_10.round(), 10);
        assert_eq!(round_11.round(), 11);
    }

    #[test]
    fn test_snapshot_builder() {
        let snapshot = SnapshotBuilder::new()
            .round(10)
            .hull(3)
            .my_position(Cell { q: 2, r: -1 })
            .add_visible_ship(ShipId(2), Cell { q: 3, r: -1 })
            .add_visible_island(IslandId(1))
            .build();

        assert_eq!(snapshot.round(), 10);
        assert_eq!(snapshot.me().hull(), 3);
        assert_eq!(snapshot.me().position(), Cell { q: 2, r: -1 });
        assert!(snapshot.is_ship_visible(ShipId(2)));
        assert!(snapshot.is_island_visible(IslandId(1)));
    }

    #[test]
    fn test_builder_full_configuration() {
        let snapshot = SnapshotBuilder::new()
            .round(15)
            .deadline_ms(1200)
            .hull(4)
            .my_position(Cell { q: 2, r: -1 })
            .ally(Some(ShipId(3)))
            .moored_at(Some(IslandId(2)))
            .wind(Direction::East)
            .add_visible_ship(ShipId(4), Cell { q: 3, r: -1 })
            .add_visible_island(IslandId(2))
            .build();

        assert_eq!(snapshot.round(), 15);
        assert_eq!(snapshot.deadline_ms(), 1200);
        assert_eq!(snapshot.wind(), Direction::East);
        assert_eq!(snapshot.me().hull(), 4);
        assert_eq!(snapshot.me().position(), Cell { q: 2, r: -1 });
        assert_eq!(snapshot.me().ally(), Some(ShipId(3)));
        assert_eq!(snapshot.me().moored_at(), Some(IslandId(2)));

        let enemy = snapshot
            .visible_ship(ShipId(4))
            .expect("Ship 4 should be visible in this test");
        assert_eq!(enemy.id(), ShipId(4));
        assert_eq!(enemy.position(), Cell { q: 3, r: -1 });
        assert!(snapshot.is_island_visible(IslandId(2)));
    }

    #[test]
    fn test_builder_defaults() {
        let snapshot = SnapshotBuilder::default().build();

        assert_eq!(snapshot.round(), 1);
        assert_eq!(snapshot.deadline_ms(), 500);
        assert_eq!(snapshot.wind(), Direction::West);
        assert_eq!(snapshot.me().position(), Cell { q: 0, r: 0 });
        assert_eq!(snapshot.me().hull(), 6);
        assert_eq!(snapshot.me().ally(), None);
        assert_eq!(snapshot.me().moored_at(), None);
        assert!(snapshot.visible_ships().is_empty());
        assert!(snapshot.visible_islands().is_empty());
    }

    #[test]
    fn test_builder_multiple_visible_entities() {
        let snapshot = SnapshotBuilder::new()
            .add_visible_ship(ShipId(2), Cell { q: 1, r: 0 })
            .add_visible_ship(ShipId(3), Cell { q: 0, r: 1 })
            .add_visible_island(IslandId(1))
            .add_visible_island(IslandId(2))
            .build();

        assert_eq!(snapshot.visible_ships().len(), 2);
        assert_eq!(snapshot.visible_islands(), &[IslandId(1), IslandId(2)]);
        assert_eq!(
            snapshot.visible_ship(ShipId(2)).map(SeenShip::position),
            Some(Cell { q: 1, r: 0 })
        );
        assert_eq!(
            snapshot.visible_ship(ShipId(3)).map(SeenShip::position),
            Some(Cell { q: 0, r: 1 })
        );
    }

    #[test]
    fn observation_contains_correct_event() {
        let obs = Observation {
            round: 10,
            observation_event: ObservationEvent::System(SystemEvent::ActionRejected),
        };

        assert_eq!(obs.round, 10);

        assert!(matches!(
            obs.observation_event,
            ObservationEvent::System(SystemEvent::ActionRejected)
        ));
    }

    #[test]
    fn observation_clone_preserves_data() {
        let obs = Observation {
            round: 15,
            observation_event: ObservationEvent::System(SystemEvent::GameOver),
        };

        let cloned = obs.clone();

        assert_eq!(obs, cloned);
    }

    #[test]
    fn same_event_at_different_rounds() {
        let obs1 = Observation {
            round: 10,
            observation_event: ObservationEvent::Unknown,
        };

        let obs2 = Observation {
            round: 11,
            observation_event: ObservationEvent::Unknown,
        };

        assert_ne!(obs1, obs2);
    }
}
#[cfg(test)]
#[path = "agent_channel_tests.rs"]
mod agent_channel_tests;
