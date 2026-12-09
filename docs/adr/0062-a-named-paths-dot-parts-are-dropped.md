# 0062: a named path's `.` parts are dropped; allowed paths need none dropped

- Date: 2026-12-08
- Decided by: Designer-Wuji while Bob is away, on Coord-snapshot #11248 (ADR 0058's named paths as built).
- Spec changed:
  - SPEC-snapshot WO-snapshot-3: a named path's `.` parts are dropped before matching, so `.` names the whole
    tree; `allowed` paths are matched part by part as given; the outcome's `tree` is the snapshot's tree, not the
    commit's when paths are named.
  - SPEC-cli 02 `ccwuji save`: `--path ./src` names `src`, and `--path .` the whole tree.
  - SPEC-folders WO-folders-1: the `.` parts sparse_paths refuses are written out (`./a`, `a/./b`, `a/.`), and make
    and need both pass every path through it.

## Why
- **Named paths come from the user, as typed.** `--path ./src` and `--path .` are ordinary ways to name a folder.
  Matched part by part, `src/a` is not under `./src`, and nothing is under `.`, so the save would commit nothing
  under a path the user named. Dropping the `.` parts makes the named folder cover what is under it, as ADR 0058
  says, and `.`, the folder's top, covers the whole tree, as ADR 0054 reads it everywhere else.
- **Allowed paths come from the record, and are already clean.** folders' sparse_paths refuses every `.` part but
  a lone `.`, at make and at need, before anything is written; the lone `.` reaches save as an empty `allowed`
  list (ADR 0054). A record holding `./src` is not a state Wuji writes, so the check does not handle one.
  Coord-snapshot proposed dropping `.` parts in the shared matcher for both lists; it is not taken, as it would add a
  fix-forward and a test for a case that cannot arise.
- **`tree` keeps its meaning.** SaveOutcome's `tree` has always been the snapshot's tree. With named paths the
  commit takes only part of it, so the two differ; the spec now says which one the field holds, and nothing is
  renamed.

## Left for Bob
- `--path .` names every changed path, so all of them are committed and none is checked against `save_refuse`,
  secrets included. That follows from ADR 0058's "a named path passes both checks" and ADR 0054's "`.` is the whole
  tree"; refusing a named `.`, or keeping the pattern check for paths under a named folder, would be a new rule.
