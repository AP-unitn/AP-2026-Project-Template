# Result: support for the treasure tracker (issue #5)

AI tool: Claude (Claude Sonnet 5.5). No code was generated or changed.

## Changes made
Only the agent record under `.agents/plans/plan-2026-12-08-004/`.

## Validation performed
- Counted the cells of a hexagonal sea of radius 10 directly (cells with |q|, |r|, |s| all at most 10): 331, equal to the formula 3R(R+1) + 1.
- The formula is stated in the common code's `DefaultMap` documentation and agrees with the Main document's default radius 12 (469 cells).

## Questions and answers

### Q1. How many cells does a sea of radius 10 have?
A. 331 cells (3 · 10 · 11 + 1). The Treasure can only be on clear water that is not a rock, not adjacent to land and not on or adjacent to a corner, so the candidates are fewer than all cells; start from the clear cells. Each new clue should narrow the existing candidates instead of re-sweeping the whole sea every round, because the sea has no maximum size and the deadline does not grow with it.

### Instruction to start recording (sent right after Q1)
Student, verbatim: "Do it for this questions and the ones that are after please"
This answered my offer to create a record for the treasure tracker work. From then on, each question and answer was added here (Q2 and Q3).

### Q2. Could the treasure be on an edge?
A. Yes. The Main document (section 2.3, step 7) only forbids a rock, a cell adjacent to land, and a corner of the sea or a cell adjacent to a corner. A cell on the outer ring that is not one of those is allowed. With the default radius 12 the outer ring has 72 cells; the 6 corners and the 12 ring cells next to them are excluded, leaving 54 ring cells (counted by script, 445 cells allowed overall before land is considered). The tracker should therefore not discard the whole outer ring; at most it may drop the corners and their neighbours, and cells next to land, relying on the generation rules of the Main document.

### Q3. On a sea of radius 10, all water, how many cells could hold the treasure?
A. 307. The sea has 331 cells; with no land and no rocks the only exclusions are the 6 corners and the 18 cells adjacent to them (3 per corner: two along the edge and one inward), which are all distinct, so 331 - 6 - 18 = 307 (counted by script). With land or rocks the number is smaller.
