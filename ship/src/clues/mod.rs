mod ship_candidate;
use crate::clues::DeclareDecision::{Certain, Probable, Unknown};
use crate::clues::ship_candidate::ShipCandidates;
use common_clues::*;
use common_shared::{IslandId, ShipId};
use geometry::*;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DeclareDecision {
    Certain(Cell),
    Probable(Cell),
    Unknown,
}

pub(crate) struct ClueInfos {
    //TODO bisogna mantenere una lista di tutti i clue per quando la barca muore.
    pub verified_clues: BTreeMap<IslandId, Clue>,
    pub candidates_cells: BTreeSet<Cell>,

    pub ship_candidates: BTreeMap<ShipId, ShipCandidates>,
    pub unverified_clues: BTreeMap<ShipId, BTreeSet<Clue>>,

    pub ranking: Option<Vec<(Cell, u32)>>,

    pub map: DefaultMap,
}

impl ClueInfos {
    pub(crate) fn new(default_map: DefaultMap) -> Self {
        let mut candidates_cells: BTreeSet<Cell> = BTreeSet::new();

        for c in default_map.clear_cells() {
            //controlla sia adiacente a land.
            if !c.neighbours().iter().any(|&n| default_map.is_land(n)) {
                candidates_cells.insert(c);
            }
        }

        //controlliamo gli angoli e i loro vicini
        for corner in default_map.corners() {
            candidates_cells.retain(|x| *x != corner && !corner.neighbours().contains(x));
        }

        ClueInfos {
            verified_clues: BTreeMap::new(),
            candidates_cells,
            ship_candidates: BTreeMap::new(),
            unverified_clues: Default::default(),
            map: default_map,
            ranking: None,
        }
    }
    pub(crate) fn add_clue(&mut self, clue: Clue, island: IslandId) {
        self.candidates_cells.retain(|&c| clue.holds(c));

        //aggiorna ship_candidates tenendo conto della nuova base verificata.
        self.ship_candidates
            .iter_mut()
            .for_each(|(_, d)| d.update_candidates(&self.candidates_cells));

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
        //aggiunto un indizio dnque bisogna ricalcolare il ranking
        self.ranking = None;
    }
    pub(crate) fn rival_declared(&mut self, c: Cell) {
        if self.candidates_cells.remove(&c) == false {
            //se era gia esclusa non serve aggiornare
            return;
        }
        self.ship_candidates
            .iter_mut()
            .for_each(|(_, d)| d.update_candidates(&self.candidates_cells));
        self.ranking = None;
    }
    pub(crate) fn add_clue_unverified(&mut self, clue: Clue, ship_id: ShipId) {
        //TODO forse la logica dei bugiardi si puo spostare in ShipCandidates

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

        match self.ship_candidates.entry(ship_id) {
            Entry::Occupied(mut slot) => {
                slot.get_mut().add_clue(clue, &self.candidates_cells);
            }
            Entry::Vacant(slot) => {
                slot.insert(ShipCandidates::new(clue, &self.candidates_cells));
            }
        }
        //se non è presente un Set di Clue per ship id, ne crea uno nuovo e inserisc il Clue
        self.unverified_clues.entry(ship_id).or_default().insert(clue);

        self.ranking = None;
    }
    pub(crate) fn is_liar(&self, ship_id: ShipId) -> bool {
        match self.ship_candidates.get(&ship_id) {
            Some(s) => s.lied(),
            //se non è presente non ha mai mentito
            None => false,
        }
    }
    pub(crate) fn all_clues(&self) -> Vec<Clue> {
        /*
        ChatGPT suggested to substitute:
        let mut ret: Vec<_> = self.verified_clues.values().cloned().collect();
        let mut unverified = self.unverified_clues.values().flatten().cloned().collect();
        ret.append(&mut unverified);
        ret
        with the code below
         */

        self.verified_clues
            .values()
            .chain(self.unverified_clues.values().flatten())
            .cloned()
            .collect()
    }
    fn compute_ranking(&self) -> Vec<(Cell, u32)> {
        if self.ship_candidates.is_empty() {
            return Vec::new();
        }

        //dividiamo per il numero di ships che ha mandato almeno un indizio.
        let div = self.ship_candidates.len();

        let mut map: BTreeMap<Cell, u32> = BTreeMap::new();
        for candidate in self.ship_candidates.values() {
            for (c, w) in candidate.scored_cells() {
                let total = map.entry(c).or_insert(0);
                *total = total.saturating_add(w);
            }
        }

        let mut sorted: Vec<(Cell, u32)> = map.iter().map(|(k, v)| (*k, u32::from(*v / div as u32))).collect();

        //sort per score decrescente e cell crescente.
        sorted.sort_by(|(cell_a, score_a), (cell_b, score_b)| score_b.cmp(score_a).then_with(|| cell_a.cmp(cell_b)));

        sorted
    }
    pub(crate) fn ranked_cells(&mut self) -> Vec<(Cell, u32)> {
        if self.ranking.is_none() {
            //ricalcolo del ranking in caso non fosse piu valido o assente
            self.ranking = Some(self.compute_ranking());
        }
        match &self.ranking {
            Some(v) => v.clone(),
            None => Vec::new(),
        }
    }
    fn contributors(&self, cell: Cell) -> u32 {
        let mut count = 0;
        for x in self.ship_candidates.values() {
            if x.supports(cell) {
                count += 1;
            }
        }
        count
    }
    pub(crate) fn declare(&mut self) -> DeclareDecision {
        const QUOTA_PCT: u32 = 40;
        const MAX_CANDIDATES: usize = 40;
        const MIN_CONTRIBUTORS: u32 = 2;

        let rank = self.ranked_cells();
        if rank.is_empty() || rank.len() > MAX_CANDIDATES || self.contributors(rank[0].0) < MIN_CONTRIBUTORS {
            //non dovrebbe mai arrivarci
            return Unknown;
        }

        //se la cella con score piu alto ha score 0 è irrilevante.
        if rank[0].1 == 0 {
            return Unknown;
        }

        //se ce solo una candidata e rispetta la soglia dei due contributors torno probabile
        if rank.len() == 1 && self.contributors(rank[0].0) >= 2 {
            return Probable(rank[0].0);
        }

        //caso Certain: una sola cella rimasta dalle verificate
        if self.candidates_cells.len() == 1 {
            for c in &self.candidates_cells {
                return Certain(*c);
            }
        }

        /*
           Problematiche per caso Probable:
               - tutte le celle sono a 0: sono irrilevanti
               - con due alte, devono avere un certo distacco: es first > `k` * second
                    - k suggerito da Claude: irrilevante dalla simulazione
               - se i punteggi sono tutti bassi è facile verificare [first > k*second]
                 possiamo mettere first / sum(others) > t
                    - t suggerito da Claude:
                        - 20% aggressivo
                        - 50% prudente
               - se sono tutte candidate e ad esempio first > k*second è comunque troppo vago.
                 bisogna mettere un limite superiore per renderle valide: es rimangono massimo `j` celle
                    - j suggerito da Claude:
                        - 80 aggressivo
                        - 10 prudente
               - Più di un mittente altrimenti la sua bugia sarebbe molto efficace.

        */

        //scegliamo una via di mezzo come direbbe Montresor

        //da qui in poi abbiamo almeno due candidati
        let quota: u32 = rank.as_slice()[1..].iter().map(|(c, w)| w).sum();

        if (rank[0].1 / quota) * 100 < QUOTA_PCT {
            return Unknown;
        }

        Probable(rank[0].0)
    }
}
