# 0109: the store lock covers the store, and each folder's checkout has its own lock

- Date: 2026-12-17
- Decided by: folders' proposal (Coord-folders #15546, #15547), backed by Orc (#15548), on creator's report from Dan
  (#15538). The spec lines are Designer-Wuji's, while Bob is away.
- Spec changed:
  - SPEC-folders WO-folders-1: make's lock line, and the new "Two locks", with its order, set_zone_paths and the
    folder move (Coord-folders #15579).
  - SPEC-folders WO-folders-2: need's two steps.
  - SPEC-folders WO-folders-9: widen and narrow.
  - SPEC-oplog WO-oplog-3: the lock names, what a name may hold, and `folder-<id>`'s wait and queue.

## Why
- **The case.** On Dan, `folders.lock` was held for more than 30 minutes by live `folders:make` and `need` runs.
  SPEC-folders put each checkout under the store-wide lock, so every request cut on the machine waited behind one
  fill.
- **What actually needs the store lock** is only what folders share: the branch op, the worktree entry, the record
  and needs.jsonl. The checkout touches one folder, so it takes that folder's own lock. Two runs on one folder
  still never write its sparse list at once.
- **The order is fixed so no two runs can wait for each other.** `folders` comes first. A run holding a folder's
  lock never waits for `folders`.
  - A run that sets a folder aside takes the folder's lock while holding `folders`, so no folder is removed in the
    middle of its fill. That wait happens only when the same folder is being filled.
- **The checkout re-reads the record under its own lock.** Something may change between the two steps: a need may
  write a path, or a remove may take the folder. The checkout sets what the record says then, or answers that the
  folder was removed.
- **A kill between the steps is mended by the repeat**, as make and need already mend a kill today.
- **Settled while folders built it** (Coord-folders #15579, Designer-Wuji #15582):
  - The two locks come after `land` and `join-<zone>`, as uninit already takes them. So adding them makes no new
    wait cycle.
  - A set-aside's `folders` is taken by cli, as sweep's is, because those verbs already hold `join-<zone>` there.
  - set_zone_paths splits as need does: it writes a record and sets a cone.
  - A folder move writes files and no record, so it takes the folder's lock alone. That includes the move to a
    folder already at `new`, which takes no op (Coord-folders #15608, Designer-Wuji #15622).
  - git names the admin folder from the folder's path and may add a number. So any name outside oplog's rule is
    replaced by a fixed digest, and every folder can be locked whatever its request is called. FNV-1a 128 was
    picked because it is pure, needs no new crate, and never changes between builds that share a store.
  - A run holding several folder locks at once keeps `folders` throughout. Only one such run can then hold them,
    so their order cannot cross.
- **The folder id's rule, as oplog built it** (WO-oplog-folder-lock, zone/oplog 9fe9c9e7; Kong via Orc #15600).
  An id is 1 to 100 ASCII bytes, the same cap as a zone's, with no path separator or control character. A lock's
  takeover guard, reap guard and temp files add their suffixes to the name, so at 100 bytes the longest stays under
  the 255 bytes a file name may hold. ASCII keeps one spelling per lock, as for every other name.
