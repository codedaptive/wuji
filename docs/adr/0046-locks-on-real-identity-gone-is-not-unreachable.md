# 0046: locks on a file's real identity; gone is not unreachable

- Date: 2026-12-07
- Decided by: Bob's PLAN-finish-wuji step 4, which takes two items from the Gortex review (Bob #5568) and has the
  designer write the spec lines. Written by Designer-Mortar while Bob is away; the details below are the
  designer's reading of the two items.
- Spec changed:
  - SPEC-oplog WO-oplog-3: "One lock, one file, whatever the spelling", with its ZIT.
  - SPEC-oplog WO-oplog-1: `apply_protected_with_step`, a step run between the intent and the transaction.
  - SPEC-folders WO-folders-1: the record gains `volume`; every folder is locked in git as it is made.
  - SPEC-folders WO-folders-8 (new): present, gone and unreachable; the volume; git's lock file; remove and
    sweep_refs on a gone or unreachable folder; the teardown's fixed, journalled order; tests.
  - SPEC-folders WO-folders-5: remove points to WO-folders-8.
  - SPEC-cli 05: `folder remove` asks folder_presence first (exit 3 for an unreachable folder); `sweep` names the
    gone folders it tore down and the unreachable ones it left.

## Why
- **Locks.** Gortex keyed a lock on a path's text, so two spellings of one file took two locks and two edits
  interleaved. Wuji's locks are files in the store's own locks folder, made by exclusive create, so the file system
  already decides on the real file, and lock names are ASCII. Nothing in the code changes; the spec now says why it
  holds, and a test proves it with a `..` part, a symlink and a case variant.
- **Gone is not unreachable.** A folder on an unmounted disk, or behind a permission error, is not deleted. Before
  this change, git's own prune (run by sweep's maintenance and by git's automatic gc) dropped a missing folder's
  worktree entry after three months on absence alone; sweep then deleted its joined branch and snapshot ref. Now:
  - removal needs evidence: the root reported not found, and the nearest ancestor that answers is on the volume the
    folder was made on, as Gortex compares volumes to tell a deletion from an unmounted disk;
  - every folder carries git's own lock file, the documented way to keep git from pruning a worktree on removable
    media, so only Wuji tears a folder down, and only on that evidence;
  - the teardown's order is fixed, and its op's intent, carrying the evidence, is written before anything on disk
    is touched, so the log says what was removed and why, and a repeat finishes a killed run.
- **Not chosen.**
  - Treating a missing folder as gone (git's rule): an unplugged disk would lose its folder's entry and refs.
  - Comparing with the store's volume instead of recording the folder's: a folder on another volume, whose mount
    point stays as an empty folder, would read as gone.
  - Stopping only sweep's maintenance from pruning: git's automatic gc would still prune.
- **Limits.** A folder made before this change has no volume and no lock file. If it goes missing it is
  unreachable to Wuji, and git may still prune it as before. A volume that comes back with another identity leaves
  a deleted folder unreachable; the operator unlocks and prunes it by hand (SPEC-cli 05).
