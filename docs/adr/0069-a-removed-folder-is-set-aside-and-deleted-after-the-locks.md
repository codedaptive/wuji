# 0069: a removed folder is set aside, and its files are deleted after the locks

- Date: 2026-12-09
- Decided by: Orc-Wuji #11714 with its pick, amended, from creator's evidence (#11633, #11713). Written by
  Designer-Wuji while Bob is away. Not in 0.9.3: folders builds it after the release.
- Spec changed: SPEC-folders WO-folders-8 "The teardown's order" (steps 3 and 6) and its new "Set aside" bullet,
  WO-folders-5 (sweep_set_aside); SPEC-gitio's table (nested_pins, q20); SPEC-cli 05 (folder remove, keep, drop and
  sweep).

## Why
- **One removal held every verb off for minutes.** In moot, pid 19906 held `oplog.lock` while its only child,
  `git worktree remove`, deleted a whole-tree folder: 37,905 files and 3.2 GB of build output, at 0 to 16% CPU,
  with core.fsmonitor unset. Nothing was waiting on a lock. It was teardown step 3 itself, the step of
  `apply_protected_with_step`, which runs under the op log's lock, and every other verb in the repository was
  refused meanwhile. Deleting files takes as long as the folder is large, so no limit fixes it. Only taking the
  deletion out of the lock does.
- **Set aside, then delete.** Renaming the folder's root to a sibling is instant on one volume. git then finds the
  folder gone and removes only its entry, as it already does for a gone folder (WO-folders-8). The op closes, the
  locks go, and only then are the files deleted. This is creator's suggestion, and Orc's pick.
- **git's own refusals are asked first** (amended). Checked on git 2.56: `git worktree remove` without `--force`
  refuses a folder holding an untracked file (exit 128, "contains modified or untracked files"), and removes the
  entry of the same folder renamed aside with no check at all (exit 0). It also deletes the entry's admin folder
  with a `modules` folder in it, which in place it refuses ("working trees containing submodules cannot be moved or
  removed"). The first refusal carries weight in Wuji. remove's caller checks `saved` against the folder's last
  snapshot (folder_saved_state), and the teardown deletes that snapshot ref, so a change that was snapshotted but
  never saved was kept only by git's refusal. So the step asks git for the folder's changes against its commit
  (q36, as git's own status check) and refuses as git would. A folder that may hold a submodule is not set aside,
  and git's remove runs on it in place, as before.
- **A rename that fails is no refusal** (amended). Orc's pick refused when the rename failed. But a root that is a
  mount point, or a Windows folder in use, cannot be renamed and can be removed in place, as today. Refusing would
  strand a folder git can remove. So a failed rename runs today's removal, with today's wait.
- **Refined 2026-12-09** (Coord-folders #11820, its pick taken). The set-aside file holds the op's id as well as its
  key, and sweep_set_aside asks oplog open_intent with the op id. open_intent matches an op id (oplog
  open_intent.rs:23), and a key names no one op: a repeated remove applies its op again under a key that ends in
  the new op id (folders delete_folder_refs.rs:50).
- **Refined 2026-12-09: as folders built it** (Orc #11878, folders' squash ltxtlnwl). Written as built; none of it
  changes what anyone relies on.
  - The set-aside forms are new entry points beside the unchanged remove, keep and drop_attempts, so cli's build
    stands until it moves: remove_set_aside (which also carries ADR 0070's receipts and joined rule),
    keep_set_aside, drop_attempts_set_aside, then finish_set_aside, which the caller runs once it holds no lock.
    The plain forms go once cli calls these, and these keep their names.
  - Steps 2 and 3 run in the other order for a folder set aside. The refusals are asked, the file is written and
    the root renamed, and only then does the lock file go before git removes the entry. A refusal before the rename
    therefore touches nothing, and while the root is missing the locked entry is safe from git's prune.
  - git's status refusal comes back as FolderError::MoveRefused naming the paths, and cli words it for the verb.
  - An op that closes Failed after its step ran leaves what it set aside to sweep_set_aside. The spec was silent
    on this.
  - keep sets aside every attempt folder it removes, the kept attempt's included, since its work is on the request
    branch by then.
- **Kills.** The set-aside path is listed under the store before the rename, keyed by the op. A kill after the
  rename leaves the folder gone from its path, with evidence (the parent answers on the record's volume), so a
  repeat removes it as gone. Sweep deletes listed files whose op is no longer open, which also catches a deletion
  that failed. A listed path that does not exist is dropped. The intent's values name the set-aside path too, so
  the log says where each folder went.
- **Not taken.** Deleting from a detached child after the verb answers: a verb would then return with its work
  still running, and a kill of the parent tells nobody. The verb deletes the files itself, after its locks. The
  caller still waits for its own deletion, but no other verb does.
