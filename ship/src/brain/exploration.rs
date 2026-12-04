use crate::agent::Action;
use crate::brain::state::State;
use crate::brain::{DecisionContext, DecisionModule, StateEvaluation};

pub(crate) struct ExplorationModule;

impl DecisionModule for ExplorationModule {
    fn evaluate(ctx: &DecisionContext<'_>, current: State, candidates: &mut Vec<StateEvaluation>) {
        todo!()
    }

    fn select_action(ctx: &DecisionContext<'_>, state: State) -> Action {
        todo!()
    }
}
