# 0126: the file system test owner's hooks, and set B's interface lines

- Date: 2026-12-23
- Decided by: Designer-Wuji, while Bob was away (RD-away), on gitio's set B findings (Coord-gitio's pick, passed on
  by Orc-Wuji), join's question on a path that is not unicode, and Orc-Wuji's pick for snapshot's run_in_group. On
  Bob's review list.
- Spec changed:
  - SPEC-api contract cases, file_system: FileSystemOwner gains `clones() -> bool` and `set_mtime(path, secs)`.
    The clone case requires a clone from an owner that clones here and a refusal from one that cannot. The
    measure_tree case checks a link's length and the newest of two times the owner set.
  - SPEC-api wuji-types: check_protected_moves and recovery_outcome, the decisions oplog and LogMemory share, and
    measure_entry, which both file systems add each entry by, are written down.
  - SPEC-gitio "A folder that is not there": worktree_remove's worktree is not checked. A linked worktree whose
    folder is gone is removed without force.
  - SPEC-join WO-join-5: a conflicted path that is not unicode is never filled. That is decided from the path before
    git is asked, so a zut proves it on the stand-in.
  - SPEC-snapshot wave 3: `run_in_group(runner, program, args, folder, limit)`, and land's bisect passes the Runner
    in.

## Why
- **The clone case could be passed by refusing.** It took Refused from any implementation, because the real clone
  refuses every dir on Linux, so a stand-in that refused everything passed it. The owner now says which answer is
  due on this platform, and the case holds each side to it. That fact belongs to the test owner, not to FileSystem:
  folders reports whatever clone_tree answers and never asks beforehand, so no caller of the trait needs a "cannot
  clone here" answer. Putting it on the trait would add a method only tests read.
- **The newest check could not tell newest from oldest.** The stand-in stamps a new entry 0, so a case that only
  writes files cannot set two different times. The owner sets them. The real owner uses std's File::set_modified and
  the stand-in Memory::set_mtime, so the shared case catches the stand-in drifting from the real one. The times are
  after the present, so a folder's own time, which counts toward newest too, never wins.
- **Public functions get a promise.** check_protected_moves, recovery_outcome and measure_entry are public in
  wuji-types because two implementations call each one (house rule 1). ADR 0123 records why the lock rules moved
  there, and these lines give the other three their text.
- **worktree_remove's worktree may be gone.** The no-folder refusal exists so a gone folder never reads as "not a
  git repository". worktree_remove runs in the repository folder, and removing a gone worktree's entry is exactly
  what teardown needs. Checking that folder would refuse the case the contract proves.
- **Tree paths stay text.** Wuji writes no tree path that is not UTF-8. gitio already fails one, and only a Linux
  repository can hold one. Making GitObjects' tree paths bytes would change every caller to serve a path Wuji
  refuses anyway. Join's rule is about the path, so it is decided from the path, and the stand-in can prove it.
- **run_in_group takes a Runner.** land's bisect calls snapshot's run_in_group for its probes. With a Runner argument,
  snapshot depends on the Runner interface and never runs a process itself (house rule 3). land passes in the Runner
  its own caller gives it.

## Not chosen
- **`can_clone` on FileSystem.** No caller of the trait would read it.
- **Moving the clone case to real-only tests.** The stand-ins would then go unchecked against the real clone's
  answers.
- **GitObjects tree paths as bytes.** Every caller would change for a path Wuji never writes.
