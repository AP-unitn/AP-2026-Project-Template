# Chart review

The user asked for a bug check of six methods. No follow-up questions were asked. The attachment matches the working file. Only review records were added.

- cargo test --offline stopped before tests with eight compiler errors. status_of formats ShipId with Display at line 643. Use Debug. can_see at lines 502–516 treats ShipStatus as optional, references view_ship, uses incorrect position field patterns and returns unit or None where bool is required. It also omits allied vision.
- view_for at line 897 writes the viewer's cell for every visible target. Store Some(position) from the target.
- spectator_view at line 935 skips sunk snapshots. Protocol 10.1 checks every ID against view_for. Populate views unconditionally and leave sunk positions empty.
- advance_round still panics via todo!().
- No functional defect found in iter or get by inspection. The outer borrow in get is redundant. Panic documentation is stale.
- Formatting check found existing differences. Formatting passed on a temporary copy. Source edits were preserved.
