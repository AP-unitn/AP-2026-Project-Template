# Result: warning policy and pre-push check of the Island code

AI tool: Claude (Claude Sonnet 5.5). No project code was generated or changed. The student wrote the Island and its tests.

## Changes made
Only the agent records under `.agents/plans/`.

## Validation performed
Scratch copy of `main` (658b2fa) with the attached file added as `crates/islands/src/clions_island_01.rs` (assumed name) and declared in `lib.rs`. Rust clippy 0.1.97.
- Common code rev `863b81b` (committed pin): build fails with 3 errors.
- Common code rev `940ae81`: `cargo test --workspace` passes, 8 tests.
- `cargo clippy --workspace -- -W clippy::pedantic`: fails, 4 errors, 15 warnings.
- Same with `--all-targets`: 22 errors, 17 warnings in the island test build; one warning in the mockup island.
- `cargo fmt --all --check`: fails.
- Temporary probe tests (scratch copy only): `ask_history` and `repair_hull` panic with `todo!()`; a ship that stays moored receives all four levels; for the `Nearer` clue of test5 levels 1 and 2 are identical; for `Beyond` radius 2 levels 1 to 3 are identical.

## Questions and answers

### Q1. If I have some warnings and weak warnings, can I push my code?
A. Git does not block it, but the Main document requires no warnings from `cargo clippy -- -W clippy::pedantic`, and `AGENTS.md` requires `cargo fmt --all` to pass before committing. Fix them before pushing. IDE "weak warnings" are judged by what clippy reports.

### Q2. I have to add the agent record files before pushing.
A. Provided: `plan-2026-12-03-001` and `plan-2026-12-03-002`, to unzip at the repository root and commit.

### Q3. Should a ship have to leave before it can earn the next clue level?
A. (Student) Yes. Suggested behaviour, to be written by the student: remember per ship whether it was already answered during the current mooring and clear that on leaving; a further ask in the same mooring returns `Refused`, `remaining_wait` returns `None`, `has_more_to_offer` stays true while the full clue is missing; add a test for it.

### Q4. I have also seen something about getters and setters, which I did not write.
A. It is section 7 of `naming_convention.md`, a team convention. `AGENTS.md` does not reference that file, and no requirement for them was found in the course documents read. Recommendation: do not add a getter and setter for every field; public setters would let other code change the Island's clues and records, against "expose only what is strictly needed", and unused private ones would add warnings. Agree with the team on changing section 7.

### Q5. For clippy with all targets, may I have warnings under the rules?
A. The Main document's mandatory rule names `cargo clippy -- -W clippy::pedantic`, which does not check test code; `--all-targets` is not mentioned. Recommendation: clear that run too, since the crate has `#![deny(clippy::pedantic)]` (pedantic findings in tests are errors there), tests are part of the submitted code, and the cost is small. Ask the instructor to know whether it is graded.

### Q6. Clippy still reports `single_match`. I do not fully understand the suggestion; do I have to implement it to push?
(The student pasted the clippy output: one warning, `clippy::single_match`, at `clions_island_01.rs:34`.)
A. Git does not require it, but the course rule allows no warnings from that command, so it has to be resolved. `if let` runs its block only when the value matches the pattern and otherwise does nothing, which is what the `match` with an empty `Err` arm does. `break` still leaves the `while` loop, and on `Err` execution continues to the line lowering `ambiguity`. Apply it only once understood. An `allow` attribute would hide the warning but needs a real justification. The explanation should be covered by the AI declaration.

### Q7. Could I push now?
(The student pasted output from their machine: `cargo clippy -- -W clippy::pedantic` finishes with no warnings; `cargo fmt --all` ran, printing only the two nightly-option notices from `rustfmt.toml`; `cargo test` passes 8 tests with 3 warnings in test code: unused import `ShipRecord`, unused variable `i` twice.)
A. The mandatory clippy rule is met according to that output. Recommended before pushing: clear the 3 test warnings, run clippy with `--all-targets`, confirm no `todo!()` remains, add a test for leaving before the next level (the test count is unchanged), put the AI declaration in `main`, and commit the island, module declaration, `Cargo.toml`, `Cargo.lock` and `.agents/` in atomic conventional commits. The updated code itself was not seen by the AI.

### Q8. Give me only the commands that must have no warnings, separated from those nice to solve before pushing.
A. Required: `cargo clippy -- -W clippy::pedantic` with no warnings (Main document); `cargo fmt --all` must pass before committing (`AGENTS.md`). Nice to solve: `cargo clippy --all-targets -- -W clippy::pedantic` and the warnings shown by `cargo test`. Separately, undocumented panics such as `todo!()` are forbidden although clippy as run here does not report them.

### Q9. `cargo fmt --all` and the required clippy command worked, not the all-targets one. Where do I add the agent files before pushing?
A. In `.agents/` at the repository root, next to `AGENTS.md`, by unzipping the records there, then committing the folder. The all-targets run is not part of the mandatory command, so it remains recommended work.

### Q10. Why does `result.md` stop at question 8?
A. The copy last sent contains Q9. The likely cause is that an older zip with the same file name was unzipped (for example because the newer download was saved under a numbered name). A copy with a new name was sent; unzip it over the old one and commit again.

## Findings reported to the student
- `todo!()` in the two optional services panics; the latest trait says the Chart calls both after each successful mooring. Removing the overrides leaves the default `NotImplemented`.
- `ClionsIsland01` is not `pub`.
- The updated common code pin, `Cargo.lock` and the module declaration must be committed with the island.
- Staying moored is enough to improve the clue, and some levels can be identical; both need a decision.
- The AI declaration belongs in the comment of `main`, needs its sentence completed and should include this review.

## Open questions for the student
- Which git username is yours?
