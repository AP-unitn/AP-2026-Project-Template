use crate::agent::Action;
use crate::brain::state::State;
use crate::brain::{DecisionContext, DecisionModule, StateEvaluation};

pub(crate) struct SurvivalModule;

impl DecisionModule for SurvivalModule {
    fn evaluate(ctx: &DecisionContext<'_>, current: State, candidates: &mut Vec<StateEvaluation>) {
        todo!()
    }

    fn select_action(ctx: &DecisionContext<'_>, state: State) -> Action {
        todo!()
    }
}
