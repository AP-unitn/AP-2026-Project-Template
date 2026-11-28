mod ship_candidate;
use crate::clues::ship_candidate::ShipCandidates;
use common_clues::*;
use common_shared::{IslandId, ShipId};
use geometry::*;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

/*
    euristic: abbiamo due combinazioni massimali di Clue della ship
    la prima prende dal primo clue tutti quelli che mantengono credibile la combinazione (alemno una cella
    che soddisfa tutti i clue)
    la seconda parte dal primo scartato e va in ordine inverso

    si suppone che una ship non creda a troppe bugie, dunque essendo un numero contenuto con due approcci contrari
    dovremmo poter ottenere almeno una combinaizione massimale promettente
*/
pub(crate) struct ClueInfos {
    //TODO bisogna mantenere una lista di tutti i clue per quando la barca muore.
    pub verified_clues: BTreeMap<IslandId, Clue>,
    pub candidates_cells: BTreeSet<Cell>,

    pub ship_candidates: BTreeMap<ShipId, ShipCandidates>,
    pub unverified_clues: BTreeMap<ShipId, Vec<Clue>>,

    pub liars: BTreeSet<ShipId>,
    pub map: DefaultMap,
}

impl ClueInfos {
    pub(crate) fn new(default_map: DefaultMap) -> Self {
        let mut candidates_cells: BTreeSet<Cell> = BTreeSet::new();

        for c in default_map.clear_cells() {
            //controlla sia adiacente a land.
            let mut valid = true;

            if !c.neighbours().iter().any(|&n| default_map.is_land(n)) {
                candidates_cells.insert(c);
            }
        }

        //controlliamo gli angoli
        for corner in default_map.corners() {
            candidates_cells.retain(|x| *x != corner && !corner.neighbours().contains(x));
        }

        ClueInfos {
            verified_clues: BTreeMap::new(),
            candidates_cells,
            ship_candidates: BTreeMap::new(),
            unverified_clues: Default::default(),
            map: default_map,
            liars: BTreeSet::new(),
        }
    }

    pub(crate) fn add_clue(&mut self, clue: Clue, island: IslandId) {
        self.candidates_cells.retain(|&c| clue.holds(c));

        //TODO aggiorna ship_candidates tenendo conto della nuova base verificata.
        self.ship_candidates
            .iter_mut()
            .for_each(|(s, d)| d.update_candidates(&self.candidates_cells));

        // teniamo quello piu forte
        match self.verified_clues.entry(island) {
            Entry::Vacant(slot) => {
                slot.insert(clue);
            }
            Entry::Occupied(mut slot) => {
                if slot.get().is_weaker_than(clue).unwrap_or(false) {
                    slot.insert(clue);
                }
            }
        }
    }

    pub(crate) fn add_clue_unverified(&mut self, clue: Clue, ship_id: ShipId) {
        //TODO forse la logica dei bugiardi si puo spostare in ShipCandidates
        let mut a = self.candidates_cells.clone();
        a.retain(|c| clue.holds(*c));

        //l'indizio era falso al 100%
        if a.is_empty() {
            self.liars.insert(ship_id);
        }

        match self.ship_candidates.get_mut(&ship_id) {
            //se è gia presente aggiungo il clue
            Some(s) => {
                s.add_clue(clue, &self.candidates_cells);
            }
            None => {
                //altrimenti ne creo una nuova
                let new = ShipCandidates::new(clue, &self.candidates_cells);
                self.ship_candidates.insert(ship_id, new);
            }
        }

        match self.unverified_clues.get(&ship_id) {
            None => {
                self.unverified_clues.insert(ship_id, vec![clue]);
            }
            Some(v) => {
                let mut new = v.clone();
                new.push(clue);
                self.unverified_clues.insert(ship_id, new);
            }
        }
    }

    pub(crate) fn is_liar(&self, ship_id: ShipId) -> bool {
        self.liars.contains(&ship_id)
    }
}
