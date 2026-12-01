use common_clues::Clue;
use geometry::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Deref;

#[derive(Clone)]
pub(crate) struct ShipCandidates {
    /*
    Dalle candidate verificate assegna un peso su quanto sia probabile la cella in base a:
        - affidabilita del mittente
        - quanto esclude l'indizio che holda la cella
    */
    weighted_candidates: BTreeMap<Cell, u32>,
    clues: BTreeMap<Clue, u32>,
    refuted: u32,
}

impl ShipCandidates {
    pub(crate) fn new(clue: Clue, candidates: &BTreeSet<Cell>) -> Self {
        let mut s = Self {
            refuted: 0,
            weighted_candidates: candidates.iter().map(|&c| (c, 0)).collect(),
            clues: BTreeMap::new(),
        };
        s.add_clue(clue, candidates);
        s
    }

    fn reliability(&self) -> u32 {
        //fiducia piena da 100
        100 / (self.refuted.saturating_add(1))
    }

    pub(crate) fn score(&self, cell: Cell) -> u32 {
        //score finale della cella tenendo conto della affidabilita
        self.weighted_candidates
            .get(&cell)
            .copied()
            .unwrap_or(0)
            .saturating_mul(self.reliability())
    }

    fn clue_weight(clue: &Clue, candidates: &BTreeSet<Cell>) -> Option<u32> {
        let count = candidates.iter().filter(|c| clue.holds(**c)).count();

        if count == 0 {
            //se 0 celle soddisfatte il clue diventa falso
            return None;
        }

        //suggested by AI to take the log2
        Some((candidates.len() as u32 / count as u32).ilog2() + 1)
    }

    pub(crate) fn update_candidates(&mut self, new_candidates: &BTreeSet<Cell>) {
        //toglie le celle non piu verificate
        self.weighted_candidates.retain(|c, _| new_candidates.contains(c));

        let before = self.clues.len();
        let cells = &self.weighted_candidates;
        //controlla che con le nuove celle verificate si scoprano indizi falsi.
        //teniamo tutti gli indizi che soddisfano ancora almeno una cella.
        self.clues.retain(|clue, _| cells.keys().any(|&c| clue.holds(c)));

        //incrementiamo gli indizi falsi in base a quanti Clue sono stati tolti dal vettore di
        //Clue credibili.
        let newly_refuted = u32::try_from(before - self.clues.len()).unwrap_or(u32::MAX);
        self.refuted += self.refuted.saturating_add(newly_refuted);
    }

    pub(crate) fn add_clue(&mut self, clue: Clue, candidates: &BTreeSet<Cell>) -> bool {
        if self.clues.contains_key(&clue) {
            return true; // duplicato: non contarlo due volte
        }

        let Some(weight) = Self::clue_weight(&clue, candidates) else {
            //se il peso dell'indizio è None allora è falso
            self.refuted = self.refuted.saturating_add(1);
            return false;
        };

        self.clues.insert(clue, weight);

        for (cell, w) in &mut self.weighted_candidates {
            if clue.holds(*cell) {
                //aggiorniamo il peso delle celle che valide per l'indizio
                *w = w.saturating_add(weight);
            }
        }
        true
    }

    pub(crate) fn lied(&self) -> bool {
        self.refuted > 0
    }

    pub(crate) fn scored_cells(&self) -> BTreeMap<Cell, u32> {
        //per ogni chiave mappa la chiave alla tupla con lo score compreso di affidabilità
        self.weighted_candidates.keys().map(|&c| (c, self.score(c))).collect()
    }

    pub(crate) fn supports(&self, cell: Cell) -> bool {
        self.weighted_candidates.get(&cell).unwrap_or(&0) != &0
    }
}
