# WO-cli-uninit: ccwuji uninit (ADR 0096)

`ccwuji uninit --actor <name>` takes Wuji out of the repository it runs in, in one command. It does README's manual
removal steps inside the repository: the guard, the folders, the branches (with their `branch.<b>.ccvcslibParent` keys, SPEC-folders) and hidden refs, and Wuji's state. It never
deletes work found nowhere else. It never touches the remote, and never removes the program: `ccwuji uninstall` and
the installers do that.

## Where and under what
- It runs anywhere in the repository: the main working tree, a Wuji folder, or any other worktree. It acts on the
  common git folder. The git floor runs first (01), as for every verb that runs git.
- It reads the config first, read-only and under no lock, for the zones (01:28), the origin branch, the remote and
  `receipts`. Then it takes every lock but `oplog`: `land`, then each config zone's `join-<z>` in zone-name order,
  then `folders`, as after-publish orders them (06). Then it runs oplog recover, as every verb that writes does. A
  held lock is exit 4, as everywhere (01). With no config it takes `land` and `folders` only, then answers as below.
- **No config** (`<common dir>/wuji/config.json` absent):
  - with no Wuji branch, ref, folder record or hook left either, it answers exit 0, outcome `nothing`: "nothing of
    Wuji's is in this repository". On this path only, once those checks find nothing, a `.code-chi/wuji.toml` left
    by an uninit stopped after its state folder went is deleted before the answer. So a repeat after a finished
    uninit changes nothing.
  - otherwise it is exit 3, outcome `no-config`, nothing changed: "Wuji's config is gone, so uninit cannot tell
    landed work from work found nowhere else". next: `ccwuji init` with the repository's values, then
    `ccwuji uninit` again.

## The checks, before anything changes
Every check runs. Each finding is named once, in the order below, sorted within a check, on one line each: exit 3,
outcome `work-left`, no owner (each line names the folder or ref that holds the work), with nothing changed. The
`next:` is that of the first finding. A repeat with nothing left to name goes on to the removal.
1. **A folder with work not saved.** A Wuji folder (zone, request, attempt or checkout) whose files differ from its
   branch tip, as remove reads saved (SPEC-folders WO-folders-5: folder_saved_state's tree against the tip's, and any
   file the cap refused; a checkout's with its Checkout target, SPEC-snapshot). Line: `<path> has work that is not
   saved`. next, for a request, attempt or checkout folder: `cd <path>, then ccwuji save`; for a zone folder, whose branch only join and publish move: `git -C <path> stash push
   --include-untracked`, which keeps the changes in git's stash, outside Wuji's names.
   The folders a file read cannot answer come from folders `uninit_folder_checks` (SPEC-folders WO-folders-5):
   - a gone folder whose last snapshot holds a tree its branch tip lacks, unless that snapshot is held elsewhere
     (below). Line: `<path> is gone, and its last snapshot <ref> holds work its branch does not`. next: `git branch
     <a name of yours> <ref>`. A gone checkout is one of these, its snapshot `refs/wuji/checkout-snap/<branch name>`
     read against its own branch's tip, with the same line and next. The line names no parent and no zone.
   - an unreachable folder. Line: `<path> cannot be reached: <why>`. next: `make <path> reachable again (mount its
     volume), then ccwuji uninit again`.

Checks 2 to 5 read refs. A ref's work (or a snapshot's, in check 1) is **held elsewhere** when its tip is an
ancestor of the origin branch's tip or of any branch or tag outside Wuji's names (`zone/`, `req/`, `try/`,
`refs/wuji/`). The origin branch is the local `refs/heads/<origin_branch>`, as everywhere in Wuji (01), never the
remote's: a local branch behind the remote makes uninit refuse more than it needs to, and never lose work. So the next step that keeps a
finding's work is one command, `git branch <a name of yours> <ref>`, and the repeat then passes it.

2. **A request not joined.** A branch `req/<z>/<r>` that is not joined to `zone/<z>` (SPEC-folders "Joined", with
   the config's `receipts`) and not held elsewhere. Line: `req/<z>/<r> has work its zone does not hold`. next:
   `cd <its folder>, then ccwuji join`; with no folder, `git branch <a name of yours> req/<z>/<r>`.
3. **An attempt not kept.** A branch `try/<z>/<r>/<k>` whose tip is not an ancestor of `req/<z>/<r>`'s and not held
   elsewhere. Line: `try/<z>/<r>/<k> has work its request does not hold`. next: in the request's folder, `ccwuji
   folder keep <k>` or `ccwuji folder drop`; with no request folder, `git branch <a name of yours>
   try/<z>/<r>/<k>`.
4. **A zone not landed.** A branch `zone/<z>` not held elsewhere. A zone with nothing new since the last publish
   sits on origin (after-publish moves it there, SPEC-land 05), so this is joined work that has not reached origin.
   Line: `zone/<z> has joined work that origin does not hold`. next: squash, land and publish it, or `git branch
   <a name of yours> zone/<z>`.
5. **Kept work of a dropped request.** A ref under `refs/wuji/dropped/` not held elsewhere. Line: `<ref> keeps a
   dropped request's work`. next: `git branch <a name of yours> <ref>`, or `ccwuji sweep --ref <ref>` once you no
   longer want it (SPEC-folders "Dropped refs are kept"). A ref under `refs/wuji/kept/` not held elsewhere (a
   removed checkout's, ADR 0173) is named the same way, with the line `<ref> keeps a removed checkout's work` and
   the same next.
6. **Something Wuji has not finished.** A landing in flight (`landing.json`), a join or zone replay paused on a
   conflict (`wuji-join.json`, `wuji-zone-replay.json`), or a `ccwuji commit-files` not finished. Line and next:
   - a paused join or zone replay: what it is and where, in the words `ccwuji status` uses for it, and the step
     `ccwuji status` gives for it there;
   - a landing: `a landing is in flight (<path of landing.json>)`; next: `ccwuji publish` or `ccwuji back-out`, as a
     refusal for a landing in flight says it elsewhere (06, withdraw's Landing);
   - a stopped commit-files (the `wuji-commit-files-pending` marker, 06): `a ccwuji commit-files run stopped part way
     in <folder>`; next: `cd <folder>, then ccwuji commit-files <the marker's paths>`, whose repeat finishes it (06).

So nothing a check names is lost. What uninit removes after them is held elsewhere (by origin, a zone, a request, or
a branch or tag of yours) or is Wuji's own bookkeeping: snapshots of saved folders, op records, locks, and evidence
records, which publish pushed with origin.

## The removal, in this order
Each step is repeat-safe. A kill at any point is finished by running uninit again: the state folder goes last, so a
repeat still reads the config.
1. **The guard.** land `guard_uninstall` (SPEC-land 06) deletes Wuji's hooks from the store's hooks folder: its two,
   and the chained ones, each a file whose text is exactly Wuji's script. It also deletes `guard.json`. A hook that is
   not Wuji's is never touched.
   - In a hooks folder that core.hooksPath sets in the global or system config (ADR 0086's scoped read), it deletes
     no hook, since other repositories may run from it. The answer's line names the folder, with ADR 0094's words:
     delete Wuji's two hooks there only once no other guarded repository uses them. The line also says that, with
     guard.json gone (step 4), those hooks fail closed in this repository and refuse every ref update (SPEC-land 06),
     and gives the step that ends it here: `git config core.hooksPath <common dir>/hooks`, a value in the
     repository's own config, which git reads over the shared one.
   - core.hooksPath is never changed. When this repository's own config sets it, the line names its value and the
     chain guard.json recorded (`your own hooks are in <chain>: git config core.hooksPath <chain>`).
2. **The folders.** folders `remove_every_folder` (SPEC-folders WO-folders-5) takes every folder with a Wuji record
   out: attempts first, then requests, then zones, each unlocked in git, its worktree entry and Wuji records removed,
   and its files set aside. Build output goes with its folder. Then the set-aside files are deleted: finish_set_aside
   with the list it answers, then folders `sweep_set_aside`, which also deletes any an earlier run, remove or sweep
   left. This is the one verb that deletes set-aside files under its locks. Its locks end with the state, and step 4
   deletes the files that record each set-aside folder, so the deletion comes first, and no verb starts in a
   repository half taken out while it runs.
   - remove_every_folder failing (a folder git will not remove: exit 5, naming it and why) still runs
     sweep_set_aside, which finds every folder this run set aside, then stops: steps 3 and 4 do not run, and the
     repeat finishes.
   - sweep_set_aside answering Err (FolderError::Git: git could not give the common dir, SPEC-folders) at either
     call. Steps 3 and 4 do not run, since step 4 would delete the records of folders not yet swept. The repeat
     finishes. Coord-cli #19209:
     - After remove_every_folder failed: that failure's answer stands, with its exit, outcome, next and lines. One
       line, `the set-aside folders were not swept: a git run failed`, stands where its set-aside lines would. In a
       folder failure's answer that is after the failure's own lines and before the guard line. In a lock fault's
       answer, whose guard line comes first, it is after the fault's lines (as built at zone/cli 3c11c536a).
     - After every folder was removed: exit 5, outcome `failed`. The lines are:
       - `ccwuji uninit: a git run failed`, as folders_error_report words FolderError::Git;
       - `the set-aside folders were not swept`;
       - a `left files set aside at <path>: <why>` line for each folder finish_set_aside could not delete;
       - `removed the guard's <n> hooks and <n> folders; the branches, refs and state are kept`;
       - the guard's line from step 1, when there is one.
       No `nothing changed` line. next: `fix what it names, then ccwuji uninit again`, as for a folder git would not
       remove.
   - An Unreachable folder it refuses (one that became unreachable after check 1) is exit 3, outcome `refused`, the
     line `<path> cannot be reached: <why>`, then `removed the guard's <n> hooks; nothing else changed`; next: `make
     <path> reachable again (mount its volume), then ccwuji uninit again`.
   - A set-aside folder whose files could not all be deleted is named in the answer, as sweep names it, followed by
     `; delete it yourself`, since step 4 deletes the record of it. The removal goes on.
3. **The refs.** Every branch under `zone/`, `req/` and `try/`, and every ref under `refs/wuji/`, deleted in one ref
   transaction (gitio). The guard is gone by then, so no hook runs on it. Branches Wuji did not make (origin,
   integration, any other) are never touched.
4. **The state.** `<common dir>/wuji/` is deleted: everything in it but `locks/`, then the locks are released, then
   the folder itself. Then `<common dir>/.code-chi/wuji.toml` (01 Config, ADR 0192), last. A repeat after a state
   folder that could not be deleted in full still reads the merge rules while `config.json` is left; once
   `config.json` is gone, the repeat takes the no-config path above.
   - Only `wuji.toml` leaves `.code-chi/`. Other files there and the `.code-chi/` folder itself, even when empty, are
     never touched. A `wuji.toml` that cannot be deleted is a path left in Wuji's state, as below.
   - **Locks it does not hold.** First, before anything in the state is deleted, every other lock file in `locks/`
     (with its guards and wait tickets) is judged as a taker judges it, by oplog's clear_dead_locks (SPEC-oplog
     WO-oplog-3). A kill can leave one that no later verb takes over: a `folder-<id>` lock of a folder whose
     worktree entry was already removed, which git no longer lists. recover closes that folder-remove op's intent,
     but the lock stays. A dead holder's lock is removed, as a takeover would remove it. A live holder's is exit 4,
     as any held lock is (01), naming the lock and its holder, with steps 1 to 3 standing and the state kept; the
     repeat finishes. Its lines are the held-lock answer as 01 words it, without `; nothing ran`, then the counted
     line of "The answer" ending `; the state is kept` in place of `, and Wuji's state`, then the guard's line and
     the set-aside lines, as in "The answer".
   - The no-config answer `nothing` ("No config" above), which deletes what is left of the state, judges the lock
     files the same way first.
   - **Never `removed` while state remains.** A state folder that cannot be deleted in full is exit 5, outcome
     `failed`. Its lines are the counted line of "The answer" without `, and Wuji's state`, then the guard's line
     and the set-aside lines, as in "The answer", then one line `<path> is left in Wuji's state` for each path left
     in it; next `repeat the same command`. On the no-config path, where steps 1 to 3 did not run, the answer has
     only the `<path> is left in Wuji's state` lines.

## The answer
Exit 0, outcome `removed`, only once `<common dir>/wuji/` is gone. Lines, in order:
- what was removed, counted: `removed the guard's <n> hooks, <n> folders, <n> branches and <n> hidden refs, and
  Wuji's state`;
- the guard's line from step 1, when there is one;
- `left files set aside at <path>: <why>; delete it yourself`, for each set-aside folder step 2 could not delete;
- `git set extensions.worktreeConfig for Wuji's sparse folders; it stays, since Wuji cannot tell whether it was set
  before: git config --unset extensions.worktreeConfig removes it`, when the repository's config sets it;
- `the remote <remote> keeps what Wuji pushed: list it with git ls-remote <remote> 'refs/wuji/*' 'refs/wuji-backup/*'
  and delete each with git push <remote> --delete <ref>`, always. Commits that reached origin stay, as any commit;
- `the machine keeps what is not this repository's: the folder ccvcslib-git-slots-<user id> in the system's temporary
  folder, and ~/.local/state/ccwuji`.

next: `to take ccwuji off this machine as well, remove it the way you installed it`.

`--json`: `removed` {`hooks`, `folders`, `branches`, `refs`, each a list of names or paths, sorted} and `left` (the
lines after the first, as strings). A refusal's `--json` gives `findings`, one object per line: `check` (1 to 6),
`name`, `line`.

## Help
08's Setup table carries the `uninit` row.

## Tests
- **ZUT:** the checks as data (folders, branches, tips, refs, files present), each finding and its order; the
  answer's lines and `--json` from a removal's counts.
- **ZIT (cli zone),** each on its own throwaway repository with a bare remote:
  - init, guard install, a zone folder and a request joined, landed and published, then uninit. Exit 0, and after it
    no `wuji/`, no Wuji branch or `refs/wuji/` ref, no worktree entry for a Wuji folder, no Wuji hook, and origin and
    integration where they were. A second uninit is exit 0, outcome `nothing`.
  - each check refuses, exit 3, with every ref, folder, hook and file as before: an unsaved request folder; a request
    not joined; an attempt not kept; a zone with joined work not landed; a dropped ref; a join paused on a conflict.
  - a hook that is not Wuji's, beside Wuji's, stays. A chained guard's hooks all go, and the line names the chain.
  - a hooks folder set in the global config (a throwaway `HOME`, so no real config is read) keeps its hooks, and the
    line says so.
  - the repeat after a removal stopped part way: the folders removed by hand first. uninit finishes, exit 0.
  - a folder git will not remove, after another folder was set aside in the same run: exit 5 naming it, the set-aside
    folder's files and set-aside file gone, every branch still there; the repeat once git allows it finishes, exit 0.
