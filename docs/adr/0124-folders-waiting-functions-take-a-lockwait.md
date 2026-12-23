# 0124: folders' waiting functions take a LockWait

- Date: 2026-12-23 (the spec line was written on 2026-12-22, zone/orc 28154f6a, and built in wave 3 set B,
  zone/folders 2b9ab8de9)
- Decided by: Designer-Wuji, on Coord-folders' proposed shape (#18124), for SPEC-cli 01's wait line (the lock-hold
  set). Recorded on Coord-folders' ask (#19543, via Orc #19547). On Bob's review list.
- Spec changed:
  - SPEC-folders "Two locks", "The wait" and "Its shape": every public folders function that waits for `folders`
    or a folder's lock takes `wait: folders::LockWait<'a> {bound: Duration, notify: &'a dyn Fn(&LockName,
    &LockRecord)}`, Copy, with public fields, in place of `folders_wait: Duration`. FolderLocks carries it along the
    set-aside chain. FolderSetup and RestartZone do not hold it.
  - SPEC-folders "The folders wait": only the `_waiting` forms take these locks, through the log's waiting lock.
  - SPEC-cli 01: a command waiting for a lock names that lock and its holder once on stderr.

## Why
- **The wait line needs the notifier inside folders.** A command waiting for `folders` or a folder's lock must say
  which lock and whose, once, when the wait starts (SPEC-cli 01). Only the lock's taker knows when that is. folders
  takes those locks, so each of its waiting functions has to carry the caller's notifier down to the lock call, as
  oplog's with_lock_notifying already takes one.
- **One value, not a second argument.** The bound and the notifier always travel together. As one value they take
  the place of `folders_wait`, so no signature grows, which keeps them clear of clippy's
  too_many_arguments. ADR 0119 made the same choice for oplog's LockRequest.
- **Fn, not FnOnce.** One call can wait on several locks: a restart waits for `folders` and then the folder's lock
  (with_folder_locks). The notifier is called once for each lock whose wait starts, with that lock's name, so it
  must be callable more than once.
- **Not in the setup values.** FolderSetup and RestartZone describe what to make. The wait belongs to one call and
  its caller's output, so it stays an argument. FolderLocks, which is the chain of locks one call takes, carries it.

## Not chosen
- **A notifier argument beside `folders_wait`.** Coord-folders' first shape. It adds an argument to every waiting
  function and splits two facts that are never used apart.
- **The notifier in FolderSetup.** It would tie a per-call output to a value that describes the folder, and would
  leave the waiting functions that take no FolderSetup without one.
- **FnOnce.** It cannot serve a call that waits on two locks.
