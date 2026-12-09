# 0063: a pack of the refs covers evidence refs, and is not a move

- Date: 2026-12-08
- Decided by: land #11252 (ADR 0061 as written still failed gc), its four picks taken. Written by Designer-Wuji
  while Bob is away.
- Spec changed: SPEC-land 06 "A pack of the refs", its Evidence lines and its Tests.

## Why
- **gc still failed.** `git pack-refs --all` packs every loose ref, the evidence records under
  `refs/wuji/evidence/` included, and the guard refused every evidence line but an intent-listed creation. ADR
  0061 allowed a pack's two lines on the origin and integration branches only.
- **The same facts hold for an evidence ref.** A pack's copy writes the value the record already has, and its
  removal leaves the packed copy holding it, so the record is still written once and never moved (10-evidence.md).
  The hole ADR 0061 names is narrower here: a hand-made delete that passes can only take a record away, which
  makes a publish harder, never easier; a create passes only when the record already resolves to its value.
- **A pack's line is not a move.** The evidence check judges a line that moves the origin branch. A pack's line on
  it leaves the branch where it was, so judging it as a move would refuse gc whenever the current tip lacks
  today's publish items (published by a hotfix, before the rule changed, or before evidence existed).
- **Who reads the file.** land gives the packed-refs reader beside its other fact readers, so git's file format is
  read in one place; the cli passes what it reads, and the decision stays pure. A file that cannot be read gives
  no value, so the delete line that needs it is refused, as the guard fails closed everywhere else.
- **The test that would have caught it.** The ZIT records the input of a real pack-refs in a repository holding
  every guarded kind of ref and feeds it to land's decision, since cli's installed hook moves to the new entry
  point only in a later round; Nagatha's RIT runs the pack with the guard installed.
