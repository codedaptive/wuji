# 0143: wave 5's method tables and the wuji-types moves they need

- Date: 2026-12-24
- Decided by: Designer-Wuji, while Bob was away (RD-away), from the five lanes' surveys that ADR 0142 asked for
  (Coord-join, Coord-snapshot, Coord-folders, Coord-land and Coord-oplog, on develop 26c05c0c0 with each lane's
  drop-reexports member). On Bob's review list.
- Spec changed:
  - SPEC-api: the wave 5 tables, JoinOps' 13 new methods, SnapshotOps' 6, LogOps' 7, FoldersOps' 33 and LandOps' 42.
    A wuji-types "wave 5" bullet listing the types, constants and pure functions that move in. `Join::new(git, log,
    fs)` and `Snapshot::new(git, log, fs, runner)`. The op log's folder is moved by the program before it builds
    the Log. Two unused arguments go. The make methods take the setup's values. OpRecord's JSON format moves to
    wuji-types whole.
  - SPEC-join, SPEC-snapshot, SPEC-folders, SPEC-land and SPEC-oplog: each "Wave 5" section names its table and its
    moves. SPEC-join drops recorded_base and SPEC-oplog drops history_matches from the method lists, since both are
    pure.

## Why
- **The tables are the surveys, filtered by three rules already in the spec.** A function only tests call gets no
  method ("no caller, no method"). A function the program needs to build a handle stays a function (local_origin
  and origin_guarded, ADR 0142). Everything else verbs calls with a git, a file, a log or a process in it is one
  method, in the function's own shapes, without the handles.
- **A pure function is never a method; it moves to wuji-types.** verbs depends on wuji-types and wuji-api only
  (SPEC-cli "Wave 5"), so a pure function verbs calls must live in one of them. Behind a trait it would give the
  stand-ins nothing to stand in for: a stand-in answers what a test set, and a pure function's answer is already
  decided by its arguments. So all of them move, for every lane alike: 2 from join, 5 from snapshot, 10 from
  folders, 6 from land and 6 from oplog. ADR 0142's text left the case of a pure function only verbs calls open;
  this closes it.
  - **The cost is land's guard decision.** guard_decide_with_packs is pure and the guard hook calls it, so it moves
    with the decisions it calls (guard_decide, guard_decide_with_evidence, guard_decide_with_hotfix). The other
    reading of house rule 4 keeps a kit's decisions behind its trait. It would make the guard's verdict a LandOps
    method that LandMemory answers from what a test set, and keep the code in land. This ADR chose the uniform rule.
    It is the one call here Bob may want to turn.
- **Every type verbs names moves with them.** For the same reason: the methods' arguments and answers, and the
  types cli's code names from those crates today. The ones that stay are the ones only a crate itself uses:
  FolderSetup (the make methods build it), oplog's LockRequest (verbs locks through LogOps), folders'
  crate-private Dropped in attempts.
- **One name, one item.** wuji-types exports at its root. join's RecordedBase (an enum: what a join op recorded)
  and folders' RecordedBase (a struct: a folder record's base) cannot both move under one name. folders' keeps it,
  being the record's own word with 33 cli sites, and join's becomes `OpBase`, cli's own name for the conversion.
  A uniqueness check over every moved name found no other clash.
- **The op log's format moves whole.** encode_marked_record is pure, and verbs calls it to print `ccwuji log
  --json`. It calls the valued encoder, which encodes an OpRecord. Moving only the encoder would split the op log's
  line format between two crates, so encode and decode move together.
- **The store folder's move is the program's.** It moves the folder the Log is built over, so it cannot be a
  method of that Log. It runs before the program builds the Log, as the guarded origin is found before Land is
  made. verbs then runs move_old_refs and rewrite_old_guard_hooks, and the rename keeps its order: folders, then
  refs.
- **Unused arguments go.** release_partners_settling's `zone` and force_remove_set_aside's `_saved` are never read,
  and their one caller changes in the set. A method would carry dead baggage, so both lose the argument (dead code
  is removed, rules 1).
- **The make forms.** A FolderSetup holds the git and the FileSystem, which a method may not take. Its other parts
  come first in the method, and the method builds the FolderSetup, as SPEC-folders' wave 5 section already said.
- **`_waiting` stays in the names.** The wave 4 rule drops only `_settling`, and every folders form verbs calls
  waits. The name stays the function's, so a reader finds one from the other.

## Still to come
- WO-land-15's release-line functions join LandOps' table when that order joins.
- FileSystem's and Runner's new methods come from cli's own platform calls, asked of the orchestrator.

## Seen, not decided here
- join's RequestBase and folders' RecordedBase are two shapes of one base and its partners, with cli converting
  one to the other. That is a duplication under house rule 1. It is for the review list, not wave 5.
