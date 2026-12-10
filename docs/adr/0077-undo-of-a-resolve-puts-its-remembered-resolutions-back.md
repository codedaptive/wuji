# 0077: undo of a resolve puts its remembered resolutions back

- Date: 2026-12-09
- Decided by: Bob, 2026-12-09, taking Designer-Wuji's recommendation (b), relayed by creator. Written by
  Designer-Wuji. join builds the values and the put-back call, cli the undo step.
- Spec changed: SPEC-join WO-join-5 ("What a resolve records", its ZIT); SPEC-cli 04 (undo of a resolve step).

## Why
- **An undone resolution came back without a conflict.** A resolve records each path's answer as a remembered
  resolution, keyed by the three blobs. Undo of that resolve restored the refs and the paused join, and kept the
  store. When the agent then undid back past the join and joined again, the replay met the same three blobs and
  filled the answer it had just taken back, with no conflict shown.
- **Undo takes back its own last step.** The feature list promises that, and a wrong resolution returning silently
  is the case an undo exists for. So the resolve's op names what it wrote, and undo puts it back.
- **The op's values carry it; oplog is unchanged.** Op values are already the caller's own name/value pairs
  (SPEC-oplog WO-oplog-12). Each key the round writes is one pair, with the blob it held before and the blob
  written. Undo sets back only a key that still holds what that resolve wrote, so a later resolve's answer is
  never thrown away; such a key is named and kept.
- **The limit.** A kill between the store write and the op leaves entries no record names. The repeat reads them as
  its own starting values, so its undo leaves them, which is how every undo behaved before.
- **Not taken.** (a) Keeping the store as built, a cache an undo never touches: the silent return of an undone
  answer is the problem the ruling closes. Writing the store as the op's step, so the intent names the keys
  before any write: it would close the kill window, but moves resolve onto the step form for an edge that loses
  nothing.
