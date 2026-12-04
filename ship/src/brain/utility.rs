use super::{State, StateEvaluation};

pub(super) fn select_state(current: State, candidates: &[StateEvaluation]) -> Option<State> {
    candidates
        .iter()
        .max_by_key(|candidate| (candidate.utility, candidate.state == current))
        .map(|candidate| candidate.state)
}
