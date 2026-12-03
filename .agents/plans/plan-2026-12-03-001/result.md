# Result: review of the test ideas for the patient-siege Island

AI tool: Claude (Claude Sonnet 5.5). No code was generated.

## Changes made
No source file was changed. Only this record was added under `.agents/plans/plan-2026-12-03-001/`.

## Validation performed
- Read the `Island` trait, `Clue` code and shared contract tests in the common code at rev `863b81b` (the pinned one).
- Compared it with the latest common code, rev `940ae81`.
- Checked the Main document (sections 4, 4.2, 10.5) and the course AI policy.
- Checked the repository branches `main` and `islands-workspace-setup`: both hold only the mockup island.
- No tests were run, and the student's Island code was not seen.

## Questions and answers

### Q1. Is the approach to the nine tests good, and are all cases covered?
A. The nine ideas are a good base. Refinements:
1. "Better" must mean: same kind, still implied by the original, every cell allowed by the new clue was allowed by the previous one; decide if strictly fewer cells is required.
2. Waiting: only moored ships progress, one round per `round_advance`; read-only calls and repeated asks do not speed it up; decide whether waiting counts before the first ask.
3. First visit: wait first, then a weaker clue of the same kind; exception when the clue cannot be weakened.
4. Leaving: wait restarts, tier unchanged; include leaving early, and leaving after the wait ended but before asking.
5. Berths: capacity accepted, one more gets `NoBerth`; `can_moor` reserves nothing; leaving frees a berth.
6. Already moored ship asking to moor again: choose the response; no second berth, no reset.
7. Ship with the full clue: `ask_clue` gives `NothingMore`, `has_more_to_offer` is false; refusing its mooring is a separate policy.
8. Soundness: check cell sets over a small disc, for every tier, clue kind, axis and bound.
9. At the pinned rev only `Nearer` weakening can fail; `times` below 2 returns it unchanged; other kinds can saturate or exclude nothing. `weaken` takes a map at `863b81b` and a map radius at `940ae81`.

Missing cases: full clue eventually reached; a second ask in the same mooring after a weak clue must not give `NothingMore`; ships are independent and the clue is not used up; `Wait(n)` agrees with `remaining_wait`, including the boundary round; read-only methods change nothing; precondition violations do not panic; same init and calls give same results.

### Q2. Should I paste my code here, or is that against the AI policy?
A. As read, the policy permits it for your own code (understanding, debugging, reworking). Declare the help in the `main` comment; any generated function must state it and its prompts; you must be able to explain everything. Do not paste code written by others to have it modified. If unsure, ask the instructor. Pasted code in a task prompt would be saved verbatim in `initial-prompt.md`.

### Q3. I will write the tests I know how to implement and send them. Do I need to write any comment in the project code about the test questions?
A. Add an AI usage declaration in the comment of `main` (`src/main.rs`), stating that Claude reviewed the test plan and generated no code. The policy's examples do not mention test reviews, so declaring it is the safe choice. Tests written by the student need no prompt comment; that is required for AI-generated functions. The questions and answers themselves belong in this record, not in code comments. If the AI later debugs or generates code, extend the declaration accordingly.

## Open questions for the student
- What does a second `AskClue` in the same mooring return after a weak clue?
- How many berths and how many clue tiers does the Island have?
- Does waiting count from mooring or from the first ask?
