# Result: BinaryHeap for the Dijkstra route search (issue #4)

AI tool: Claude (Claude Sonnet 5.5). No project code was generated or changed. The student implements the algorithm.

## Changes made
Only the agent record under `.agents/plans/plan-2026-12-08-002/`.

## Validation performed
- Read the `BinaryHeap` page of the official Rust documentation (through a fetch tool that summarises the page); its `PeekMut` methods were not on that page and are not listed.
- Compiled a scratch program (not part of the project, Rust 1.97, warnings denied) that calls every stable method listed in the answer; it compiled and the pop order with `Reverse` on a tuple key was as described.
- Read issue #4 "route with wind" (todo, assigned to dragosbaiu, depends on #3): Dijkstra to find the quickest move from a given cell to the target cell, taking the wind into account; shortest route; avoid land and blocked cells. The issue was read in a browser because the fetch tool was rate-limited.
- Checked the wind and movement rules in the Main document (sections 2.4, 5.4, 2.2).

## Questions and answers

### Q1. In Rust, is `BinaryHeap` the equivalent of C++ `priority_queue`?
A. Yes: both are binary heaps returning the largest element first. Differences: no comparator parameter, so a min-heap uses `std::cmp::Reverse`; elements must be `Ord` (so no `f32`/`f64`); tuples compare field by field; `pop`/`peek` return `Option`; `.iter()` is in arbitrary heap order; no decrease-key, so Dijkstra pushes duplicates and skips stale entries. Equal elements come out in an unspecified order, so make the key unique when the game must be deterministic.
Correction to the earlier answer: `push` is O(1) on average (O(log n) worst case, with an occasional O(n) when memory grows), not simply O(log n); `pop` is O(log n); `peek` is O(1).

### Q2. List the functions of `BinaryHeap` and what they do.
A. See the table in the conversation: creation (`new`, `with_capacity`, `default`, `from`, `collect`), core (`push`, `pop`, `peek`, `peek_mut`), size (`len`, `is_empty`, `capacity`), bulk (`append`, `extend`, `retain`, `drain`, `clear`), memory (`reserve`, `reserve_exact`, `try_reserve`, `try_reserve_exact`, `shrink_to`, `shrink_to_fit`), views and conversion (`iter`, `as_slice`, `into_iter`, `into_vec`, `into_sorted_vec`). Nightly-only methods (for example `pop_if`, `into_iter_sorted`, `drain_sorted`) are not usable on stable.

### Q3 (advice, not requested in detail). How does the wind affect the Dijkstra design?
A. From the Main document: every move costs one round and the wind shuts one course that changes each round (a function of the weather seed and the round), so the best route depends on the round, not only on the cell. The search state is therefore (cell, round), "Hold" is a possible step, and with all steps costing one round a plain breadth-first search by round gives the same answer without a heap. A heap is still the right tool if rocks are given a cost (half a hull) or if A* with the hex distance is used. The student must be able to justify the chosen approach (AI policy, section 3).

## Open points for the student
- Decide whether rocks, other ships and waiting are part of the route search.
- Add the sentence "asked Claude to explain `BinaryHeap` and how it relates to the route search" to the AI declaration.
