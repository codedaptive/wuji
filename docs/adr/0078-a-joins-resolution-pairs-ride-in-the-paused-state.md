# 0078: a join's resolution pairs ride in the paused state, and its final op names every round's

- Date: 2026-12-09
- Decided by: Designer-Wuji, 2026-12-09, taking the join lane's proposal from its preflight of ADR 0077. It
  carries out Bob's ruling of 2026-12-09 (ADR 0077) and changes no part of it.
- Spec changed: SPEC-join WO-join-5 ("What a join's resolves record", its ZIT), WO-join-7 (the final op's values);
  SPEC-cli 04 (undo of a resolve step).

## Why
- **ADR 0077 put a round's pairs on an op that does not exist.** Its spec gave the pairs of a round that pauses
  again to "the pause op". A pause writes only wuji-join.json and moves no ref, and the spec defines no such op. So
  the one op of a conflicted join is its last resolve's final op, and that op names what every round wrote. Undo of
  it takes the whole join's answers back, which is the case ADR 0077 closes: an agent that undoes past the join and
  joins again meets every conflict again, not only the last round's.
- **The pairs have to survive a repeat.** Two repeats lost them. A repeat after a refused final op finishes from
  the saved state and writes nothing, so it had no pairs to carry. A repeat after a refused new pause, or a refused
  save, writes the same keys again and would read its own first write as `<before>`, so undo would leave that
  entry in place. The pairs are now saved in the paused state before the store is written. A repeat keeps each
  key's first `<before>`, and a refused final op's repeat takes the pairs from the saved state.
- **The kill limit ADR 0077 accepted is gone.** Because the befores are saved before any store write, a kill at
  any later point leaves the repeat holding them. No entry is left that no record names.
- **The restored pause holds no pairs.** The state the final op records for undo leaves the list out. Undo puts
  every pair back, so the paused join it restores starts with none, and a later finish names only what it writes
  then.
- **Not taken.** An op for each pause: a new op kind for a step that moves no ref, only to carry values. Writing
  the store as the final op's step: ADR 0077 already declined it, and the state closes the same window without
  moving resolve onto the step form.
