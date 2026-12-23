# Changelog

What each version of Code Chi Wuji does, for the people and agents who use it. Versions are the workspace's version in `Cargo.toml`, and each release is the tag `v<version>` on `main`.

Versions up to 0.3.0 shipped before the project took the Code Chi Wuji name, with the program under an earlier name. The entries below are written with today's command, `ccwuji`; the verbs, flags, output and exit codes are as each version had them.

## 1.3.1

**Fix: `ccwuji folder refresh` no longer fails on a nested file that is new since the base.**

### Folders

- **A zone path that names a file inside a folder new since the base no longer stops refresh.** Refresh failed with git exit 128 ("is not a directory") because the file was handed to git's sparse cone as a folder. The folder's index and its HEAD tree now decide which paths are files, and a file goes into the cone as its parent folder.

### Known faults in 1.3.1

- Publishing into a guarded origin on this machine can fail with "git failed while reading or pushing to the remote" after the origin's working tree and index were already updated, leaving it dirty. Clean the origin by hand before the next publish. 1.3.1 does not fix this.
- `ccwuji folder remove` can wait over 100 seconds on a busy machine and print nothing while it waits. Killing it then can leave a dead lock record, which the next run takes over.

## 1.3.0

**Locks that recover from dead holders and queue fairly, protected branches, `folder restart` and `folder remove --force`, and a land that follows an origin moved outside Wuji.**

### Locks

- **A dead holder no longer keeps a lock.** The lock record carries the holder's start time: an unreaped zombie counts as dead, and a process that reused the holder's pid counts as dead. When either start is unknown only death counts, so a lock is never taken over on doubt. Host names written in two forms (case, a final dot, `.local`) read as one host.
- **Waiters take turns.** `join-<zone>` and `folders` locks keep a first-in, first-out queue of tickets. A join waits up to `join_wait_seconds` (600 by default) before it refuses, and `after-publish` waits its turn for each zone and holds one join lock at a time.

### Folders

- **`ccwuji folder restart`** moves a zone whose unpublished commits were abandoned back onto a commit of the origin branch. The old tip is kept under `refs/wuji/dropped/zone/<zone>/<op id>`, and it refuses while any request is open or any work is unsaved.
- **`ccwuji folder remove` counts a branch as joined by content** when its changes are already on the zone or the origin branch, and keeps its tip under `refs/wuji/dropped/`.
- **`ccwuji folder remove --force`** never refuses for the folder's state: it keeps the branch tip and a snapshot of unsaved work under `refs/wuji/dropped/`. Only a held lock, an unreachable folder or a failed git stop it, and each changes nothing.

### Protected branches

- `ccwuji guard install --protect <branch>` guards branches beyond origin and integration. `ccwuji promote <branch> <commit>` moves a protected branch forward and pushes it.

### Joining and landing

- `ccwuji join` uses the origin tip to skip origin's commits when replaying a request.
- `ccwuji back-out` returns integration to the local origin tip. `ccwuji publish-hotfix` reports a push refused by the guard.
- A receipt that git would remove during a merge no longer blocks a folder move.
- **Partner merges settle receipts to the requesting zone.** The requesting zone's tip supplies every conflicted receipt, `<zone>@<commit>` pins a partner at a commit, and a named request's branch is read as it stands.
- **`merge.union_tables`** unions TOML arrays of tables such as `jin.toml` by their `id`, so two sides that each add entries no longer conflict. Two different edits to one id still conflict.
- **A request's squash takes only the commits origin lacks.** A request moved onto a newer origin no longer shows origin's own commits as its own.
- **`ccwuji after-publish --move <zone>` refuses a zone whose own squash is already on origin** (exit 3, nothing moved), naming the squash and `ccwuji after-publish <zone>` as the next step.
- **A land follows an origin that moved outside Wuji,** such as a hand-pushed hotfix, when integration is behind it and no landing is in flight. A diverged integration is still refused.
- **`ccwuji init` checks the git identity first,** and Wuji commits as git would: `GIT_AUTHOR_*` and `GIT_COMMITTER_*` are passed through, then the git config.

### Known faults in 1.3.0

- Publishing into a guarded origin on this machine can fail with "git failed while reading or pushing to the remote" after the origin's working tree and index were already updated, leaving it dirty. Clean the origin by hand before the next publish. The fix is in the next release.
- `ccwuji folder remove` can wait over 100 seconds on a busy machine and print nothing while it waits. Killing it then can leave a dead lock record, which the next run takes over.

## 1.0.1

**Fixes: `ccwuji commit-files` no longer reads the rest of the folder, and reading refs is never stopped as stuck on a busy machine.**

### Commits

- **`ccwuji commit-files` reads only the paths it is given** and the folders on their way, so an unreadable or large file elsewhere in the folder no longer stops them with a git error. A named folder, a named path that is not plain UTF-8, or a very long list of what is left out still reads the whole folder, as before. Answers and refusals are unchanged.

### Under load

- **ccvcslib 1.0.4:** listing refs is never stopped as stuck, so a repository with many refs on a busy machine no longer fails with `git could not be run` while Wuji reads them.

## 1.0.0

**The spec is built: `ccwuji uninit` takes Wuji out of a repository in one command, and replay is never stopped by a time limit.** From 1.0.0 on, a release with a new feature moves the second number and a release with only fixes moves the third.

### Setup

- **`ccwuji uninit --actor <name>` takes Wuji out of the repository it runs in,** from the main working tree, a Wuji folder or any other worktree: the guard's hooks, every Wuji folder, every `zone/`, `req/` and `try/` branch and every ref under `refs/wuji/`, then Wuji's state. It never touches the remote, other branches or the program; `ccwuji uninstall` and the installers remove the program.
- **It never deletes work found nowhere else.** Before anything changes it runs six checks and names every finding, one line each with its `next:`, exit 3 and nothing changed: a folder with work not saved (or gone with a snapshot its branch lacks, or out of reach), a request not joined, an attempt not kept, a zone with joined work origin does not hold, kept work of a dropped request, and a join, replay, landing or `commit-files` not finished. Work is held elsewhere, and passes, when origin or a branch or tag of yours holds it, so `git branch <a name of yours> <ref>` keeps it.
- **A hooks folder other repositories share** (core.hooksPath in the global or system config) keeps its hooks, and the answer says they now refuse ref updates here and gives `git config core.hooksPath <common dir>/hooks`. A hook that is not Wuji's is never touched.
- **A repeat finishes a removal stopped part way,** and a repeat after a finished uninit answers exit 0, `nothing`. A repository whose config is gone but which still holds Wuji's branches or folders is refused (exit 3, `no-config`) until `ccwuji init` puts the config back.
- **uninit takes out the guard even when its `guard.json` cannot be read as Wuji's:** Wuji's hooks and the file are deleted as usual. A read or git error still stops it, naming the file.

### Under load

- **ccvcslib 1.0.3:** replay runs with no time limit, so a join or zone replay on a busy machine is never stopped part way.

## 0.9.6

**A sparse folder can be made whole where it stands, every verb answers `--help`, `ccwuji install` offers Grok in place of Cursor, and git is no longer stopped as stuck on a busy machine.**

### Folders

- **A sparse zone folder given `.` is turned whole in place,** keeping every local edit, deleted file and untracked file, where 0.9.5 refused it until its folder was made again. A repeat changes nothing. Whether a folder is whole is asked of git, never read from its record.
- **`ccwuji folder narrow` of a whole zone folder to paths without `.` makes it sparse** where 0.9.5 refused it. A narrowed folder made again keeps its narrowed paths.

### Help

- **Every verb and sub-verb answers `--help` and `-h`,** first or after other arguments, before `--`, in any directory, with no actor, and changes nothing. A word that is not UTF-8 elsewhere on the line no longer stops help. `ccwuji help --help` gives the help verb's own help.

### Install

- **`ccwuji install` offers Claude Code, Codex and Grok** (Grok Build: one skill file at `~/.grok/skills/ccwuji/SKILL.md` serves its CLI and its desktop app). `--target cursor` is a usage error; a skill an earlier version put in `.cursor` is still taken out by `ccwuji uninstall`.
- **`install.sh` on an Intel Mac with no minisign** stops with the install steps, where it fetched a minisign build that runs only on Apple silicon.
- **Each release carries `ccwuji.intoto.jsonl`,** SLSA build provenance for its archives, beside the minisign signature.

### Under load

- **ccvcslib 1.0.2:** git's output counts as work, so a git that is writing is never stopped as stuck; replay, rebase, ref writes and the snapshot's add stop only at their total limit. On a machine under heavy load, joins and publishes no longer fail with `git could not be run`.

## 0.9.5

**Commits Wuji writes are signed when git is set to sign, one request can be squashed and landed without its zone, `ccwuji need` takes several paths at once, the guard refuses a hooks folder other repositories share, and a failed git names the folder it ran in.**

### Landing

- **`ccwuji squash <zone> --only <request>` squashes one request alone.** The request's work, what it joined and what it saved but has not joined, becomes one commit on the current origin under its own ref, `refs/wuji/request-squash/<zone>/<request>`, with the trailer `Wuji-Squash-Request: <request>`. The zone's branch, its squash ref and that squash's evidence stay as they were. The answer adds `squashed <zone>/<request> alone at refs/wuji/request-squash/<zone>/<request>` (`--json` adds `request` and `ref`). A request squashed again before it publishes keeps its change ID. `ccwuji would-merge`, `ccwuji rereview`, `ccwuji evidence`, `ccwuji land` and `ccwuji publish` take it as they take any squash; its landing merge is named `land <change ID> (<zone>/<request>)`, and publish deletes its ref and names its zone with `--move <zone>` in the `ccwuji after-publish` next.
- A request whose work needs zone work origin does not hold yet is a conflict (exit 1): `commit <commit> of <zone>/<request> does not apply to origin without the zone's other work`, its files listed, nothing written, next `ccwuji squash <zone> --actor <name>`. A request with a merge commit, and a name that is not a request of the zone, are refused (exit 3) with nothing moved. `--only` with `--fix` or `--without`, or given twice, is a usage error (exit 2).
- **`ccwuji withdraw <zone> --only <request>`** takes back a request's squash before it lands, as `ccwuji withdraw` does a zone's: `withdrew <zone>/<request>'s squash: ...`, `--json` adds `request`. With nothing to withdraw it is exit 0, `nothing-to-withdraw`.
- `ccwuji land` and `ccwuji publish` refuse (exit 3) when the integration branch does not exist: `refs/heads/<integration> does not exist; nothing was written and no ref moved`, next: create it, then repeat. `ccwuji publish-hotfix` refuses it the same way before its push.

### Signing

- **Commits Wuji writes are signed when `commit.gpgSign` is true** in the git config the repository reads, with the key, format and program that config names.
- **A commit that cannot be signed** (the key is locked, or the signer fails) is exit 5, outcome `signing-failed`, in every verb that writes one: `the commit could not be signed: commit.gpgSign is on in this repository's git config`, then one `output: <line>` per line the signer wrote (`--json` `output`). Nothing is committed and the ref it would have moved stays where it was; a step that had already moved is named first. The owner is whoever holds the signing key, and next is `make the signing key available to git without a prompt (unlock it in gpg-agent or ssh-agent), then <the command as you ran it>`.

### Folders

- **`ccwuji need <path>...` takes one or more paths in one call.** Every path is checked before any lock is taken, so a path it refuses, `.` included, no longer waits on the join lock. Any refused or missing path is exit 3 with one line for each, in the order given, then `nothing changed`, and nothing is added; next `ccwuji need with paths the repository holds at this folder's commit`. Otherwise each path gets its line, `added <path> to this folder` or `<path> was already needed by this folder`, and `<path> is outside the work order: recorded as a gap` when it is. `--json` `paths` [{path, added, gap}] replaces `path` and `gap`; a refusal gives `refused_paths` [{path, why}] and `commit`.
- **Every folder move settles receipts.** A file the config's `--receipts` patterns name, untracked and in the way of a folder move, is overwritten by the incoming version, in save, join, resolve, undo, absorb, `folder keep`, `folder release`, `folder refresh`, restore, after-publish and every integration folder move. Anything else in the way still refuses the move.
- **`ccwuji status` names the changed and untracked paths a save never takes,** those under `target`, `node_modules`, `.build` or a `--build-dir` folder: `left out of the snapshot by rule, never saved: <paths>` (`--json` `left_out`), and its saved line then reads `everything else is saved`.
- An agent verb run in a worktree with no Wuji record says `<path> is not a Wuji folder: the worktree has no Wuji record`, next `ask the zone coordinator for a new request folder`.

### The guard

- **`ccwuji guard install` refuses a hooks folder shared through the system or global git config** (exit 3, outcome `shared-hooks-folder`, nothing written), since the guard's hooks there would run in every repository that uses that config. It names the value, the config file that sets it and the shared folder, and next is `git config core.hooksPath <this repository's own hooks folder>, then ccwuji guard install --actor <name> --chain <shared folder>`. `--json` `hooks_path`, `scope`, `origin`, `folder`, `own_folder`.
- `ccwuji guard status` answers such a folder with exit 0, outcome `shared-hooks-folder`, install's lines about the folder and its next, and says whether the guard's hooks are in that shared folder now. `ccwuji init` still writes its config, and adds a line saying `ccwuji guard install` will refuse the folder (`--json` `shared_hooks`, null otherwise).

### Output

- **A failed git names the folder it ran in:** `git -C <folder> <args>: exit code <n>: ...`. A folder that is not there is said so (`no folder at <folder>`) before git runs.
- **`git could not be run: ...` ends with the cause** when git was found but would not start (`; the cause: <why>`), so a git that would not start is told from a missing one.
- **A next that repeats the command repeats it as you ran it:** a hook's refusal of a commit gives `fix what the <hook> hook reports, then <the command as you ran it>`, each word quoted for the shell where it needs it, in place of `ccwuji <verb> again`.
- **The `[ccwuji] tokens saved` line is off unless switched on.** The first switch that answers decides: `CCWUJI_TOKENS_SAVED=1` or `0` for the run, then `"savings_line": true` or `false` in `~/.config/ccwuji/config.json`, then `CODETEAM_SESSION` set and not empty. `--json` always carries `savings`, and every answer that carries one is recorded in `~/.local/state/ccwuji/savings.jsonl` whatever the switches say.
- **`ccwuji stats --since <when>`** (`<n>d`, `<n>h` or `YYYY-MM-DD`; default `7d`) adds the tokens saved per repository and in total since then (`--json` `tokens_saved`), and runs outside a repository too.

### Underneath

- Wuji now uses ccvcslib 0.7.3. The lock checks run no program found on the path: on macOS and Linux they ask the system directly, and on Windows they run `tasklist.exe` and `hostname.exe` from the System32 folder.

## 0.9.4

**A request can be let go, removing a folder no longer holds other commands up, a zone left behind by a publish waits in its folder for a resolve, a conflicting squash can land on its resolution, and every `next:` runs as printed.**

### Folders

- **`ccwuji folder remove <path> --drop` lets go of a request that will never join.** It removes the folder whether or not the request joined, and keeps what would otherwise be lost under `refs/wuji/dropped/<zone>/<request>/<op id>/`: the branch tip when it has not joined, and the folder's unsaved work, snapshotted first under the same lock. A folder deleted by hand keeps its last snapshot there when that snapshot holds work its branch lacks. `--json` gives `dropped` {ref, branch, snapshot}. Only `ccwuji sweep --ref <full ref name>` deletes a dropped ref; a plain sweep never takes one. A request another folder holds as a partner is refused, naming each such folder.
- **`ccwuji folder remove` reads saved as `ccwuji status` does:** the folder's files against its branch tip, never its last snapshot. A joined folder that never saved, or whose last snapshot is older than its join's move, is now removed; one whose files match its snapshot but not its branch is refused as unsaved. A request whose work reached its zone through a rewrite of the zone counts as joined. A folder whose branch is missing is refused (exit 3) with nothing removed.
- **Removing a folder no longer holds other commands up.** `folder remove`, `--drop`, `folder keep` and `folder drop` set each folder aside beside its old place and delete its files once the command holds no lock. A deletion that fails leaves the removal standing (exit 0), names the folder (`its files set aside at <path> were not all deleted: <why>`, `--json` `set_aside_left`) and gives `next: ccwuji sweep`, which deletes it (`deleted files set aside at <path>`, `--json` `set_aside`). When the lock's release fails after the folders were set aside, nothing is deleted, each folder is named, and the next step ends `, then ccwuji sweep`.
- **A folder deleted by hand whose last snapshot holds work is kept.** `ccwuji sweep` no longer tears down such a joined folder: it names it (`left gone folder <path>: <why>`, `--json` `held`) with the step `ccwuji folder remove <path> --drop`, which keeps that snapshot. A plain `ccwuji folder remove` of it is refused (exit 3) with the same step. A commit whose message or author is not UTF-8 is compared like any other.
- **A keep that stopped before moving its folder is finished first.** When `ccwuji folder keep <k>` moved the request branch but not the request folder, `ccwuji status` says so, and save, join, absorb, undo, resolve and `folder release` finish the move before anything else. A keep whose folder move is refused by files in the way is exit 3, naming what it did, with next: move those files, then `ccwuji folder keep <k>`.
- **An attempt whose folder is gone no longer refuses keep or drop.** Its try branch's tip and any snapshot are kept, as a dropped attempt's are.
- A folder move takes in an untracked file it would write exactly as it already is, instead of refusing it.
- A folder move that had in fact finished is not run again, so a receipt rewritten in the folder no longer blocks `ccwuji save` and `ccwuji join`. A plain move that git refuses leaves the folder's index and staging as they were.

### Saving and joining

- **`ccwuji join`, `ccwuji resolve` and `ccwuji folder release` settle receipts.** A conflict on a path `--receipts` names settles to the side the work moves onto, and the answer says how many (`settled <n> receipt paths to zone`, `--json` `settled`). `ccwuji folder request --with` and `ccwuji folder refresh --with` settle the partner merge the same way.
- **`ccwuji save --path` applies the save rules under a named folder,** `--path .` included: a refused file under it stays unsaved. A file named exactly still passes, as before.
- **`ccwuji undo` of a resolve puts back the remembered resolutions** that the join's resolves wrote, every round of it, so the next join fills nothing from an answer you took back. A resolution a later resolve has changed is kept, and named.
- An undo that meets a record it cannot read back refuses with nothing written, and says to leave the files as they are and ask the zone's coordinator whether that operation must still be undone, instead of asking for a repeat that cannot succeed.

### Publishing and landing

- **A zone left behind by a publish waits in its zone folder.** When `ccwuji after-publish` (or `after-publish --move` after a hotfix) cannot replay a zone onto the new origin without a conflict, it pauses the zone in its zone folder: `zone <z> left in place: its replay onto origin conflicted at <commit>; paused in <folder>`, the files, and next `cd <folder>, then ccwuji resolve --actor <name>`; `--json` `paused`. `ccwuji status` there shows the paused replay. `ccwuji resolve --actor <name>` there writes the conflicted files with markers, and once they are fixed finishes the replay and moves the zone. Until then join, squash, commit-files, and undo or restore of the zone's operations refuse (exit 3) with that next step.
- **`ccwuji land <commit> --resolution <commit>`** lands a squash that conflicts with integration on a commit that resolves only its conflicted files (`--json` `resolution`). It is refused (exit 3, nothing landed) as `not-conflicted` when the squash lands without a conflict, and as `outside-conflicts` (`--json` `paths`) when the resolution changes other files. `ccwuji publish` names each change landed on a resolution (`--json` `resolutions` [{change_id, commit}]), and `ccwuji bisect` names the culprit's resolution (`--json` `resolution`).
- **`ccwuji publish-hotfix --catch-up`** pushes a remote that is behind, as `ccwuji publish --catch-up` does; a remote behind or diverged is refused (exit 3) as publish refuses it.
- A push that ran but that the operation log could not record is a failure (exit 5): `the push ran (pushed | refused) but the op log did not record it`. The next publish reads the remote and finishes.

### Output

- **Every `next:` runs as printed.** Each path, ref, ID or name a next puts in a command is quoted for the shell when it needs it (single quotes; PowerShell's form on Windows), and `--json` keeps it raw. A next that names a verb needing `--actor` prints `--actor <name>` for you to fill in.
- **A step in another folder starts with `cd`:** `cd <folder>, then ccwuji resolve --actor <name>`. A join refused because its zone is paused adds `, then cd <request folder>, then ccwuji join`. `ccwuji folder refresh` run on a request folder gives `cd <path>, then ccwuji join`.
- **A git that failed names its arguments,** and one stopped by a signal says so (`git <args> was stopped by signal <n>`). A git killed while Wuji checks its version is refused (exit 3) as this machine's git, not as Wuji's state.

### Install and documents

- `install.sh` fetches a pinned, sha256-checked minisign into its temporary folder when none is installed, as `install.ps1` does; the signature check is unchanged.
- **The README says what 0.9 holds and what may change before 1.0** (commands, exit codes, `--json`, on-disk formats), and how to try Wuji on a repository you already have: what it writes, and how to remove all of it. Its quick start's `ccwuji init` passes `--require-none`, so the quick start's landing runs.

### Underneath

- Wuji now uses ccvcslib 0.7.1. A failed git carries its arguments and the signal that stopped it, and a password in a remote URL is masked in git's error text and in the notice when a stuck git is stopped.

## 0.9.3

**What teams met in their first days on Wuji: receipts that conflicted on every move, folders that lagged their branch, a guard that blocked gc and a repository's own hooks, and a first push that could go neither forward nor back.** There is no 0.9.2 release; its changes are here.

### Setting up

- **Receipts settle themselves.** `ccwuji init --receipts <pattern>` (repeatable) names the receipt files a tool rewrites after every run, for example `--receipts 'validation/jin/**'` for ccjin's. In every merge Wuji makes (a join's replay, a partner merge, a squash, would-merge, a landing, the zone moves after a publish or a hotfix, and the reorder of `squash --without`), a conflict on a receipt settles to the side that merge is made onto, and the receipt is proven again after the move. There is no default: with no list, nothing settles. A repeat of init without the flag keeps the list, and `--receipts-none` empties it.
- **The guard keeps a repository's own hooks.** `ccwuji guard install --chain <hooks folder>` runs the repository's own hooks from that folder after the guard allows a move. Install over a foreign hook, or a relative `core.hooksPath`, is refused (exit 3) with the step that sets it up. In a bare repository, where a hook has no worktree, a relative chain is found against the git dir.
- **The guard lets git pack the refs.** `git gc` and `git pack-refs` work on a guarded repository, evidence refs included. The copy into `packed-refs` and the removal of the loose file are allowed when neither moves the ref; every other create or delete of a guarded ref is refused as before.

### Folders

- **A zone folder follows its branch.** Every verb that moves a zone branch (a join's fast-forward among them) brings the zone's folder with it, so the folder no longer shows a join as staged reverts. A folder that is gone, or goes while it is read, is skipped.
- **The folders lock waits.** A verb that needs the `folders` lock waits up to 120 seconds for a holder before it answers busy (exit 4). `WUJI_FOLDERS_WAIT_SECS` sets the wait in whole seconds; 0 refuses at once, as before.

### Saving and joining

- **`ccwuji save --path` commits only the named paths.** The paths not named stay in the folder as unsaved work, and are kept in the save's snapshot as always. A named path still passes the save rules. `--path ./src` names `src`, and `--path .` the whole tree. Without `--path`, save is unchanged.
- **A join replays only the request's own commits.** A request cut before its zone's squash was published no longer replays the zone's old commits on join: the replay starts at the later of the request's recorded base and its merge base with the zone.
- `ccwuji absorb`'s refusals give absorb's own next step and owner, not join's.

### Publishing

- **A remote behind or diverged from the local origin is refused, not stuck.** Before, publish read either as the remote having moved ahead, then tried to rewind the local origin and stopped there. Now a remote behind the local origin is `remote-behind` and one diverged from it `remote-diverged` (exit 3, nothing moved; `--json` gives `found` and `expected`). **`ccwuji publish --catch-up`** pushes a remote that is behind, carrying the local origin's unpushed commits with the batch. A diverged remote is a person's call: Wuji never force-pushes.
- A protected ref's refusal names the ref, who protects it and the move it refused, instead of "the op log could not be read or written".

### The operation log

- **The op log takes its own lock.** Commands under different locks share one log; a save's recovery could close another command's open intent as failed, and the guard then refused that command's move. Every writer now holds the log's own lock from its first record to its last. The guard hook takes none.
- **The guard hook reads the log from the end**, so its cost no longer grows with the log. On a busy machine the whole-log read could push a publish's ref write past its time limit.
- A step's own refusal is recorded as a refusal (`refused by its step: <why>`, exit 5), not as a malformed log.

### Underneath

- Wuji now uses ccvcslib 0.6.13. Ref writes run with no time limit, so a slow guard hook no longer gets git killed mid-publish, and the `git add` that writes a tree of files is no longer stopped as stuck.

## 0.9.1

**A slow git write is no longer stopped as stuck.**

- Wuji now uses ccvcslib 0.6.6, which no longer stops a time-bounded git write as stuck while git sits idle, for example while a ref move waits on a hook. On a busy machine 0.9.0 could stop such a write after 10 seconds.
- Correction to 0.9.0: `ccwuji need .` waits on the zone's join lock like any `need` (exit 4 while it is held), and is then refused by name (exit 3).

## 0.9.0

**A folder can hold the whole tree, and a zone can hold only the root files.**

### Folders

- **`.` is the whole tree.** A zone's paths (`ccwuji init --zone orc=.`) or a request's (`ccwuji folder request --paths .`) may hold `.`, alone or with other paths. Its folder is whole: every file of the commit is checked out, and git keeps no sparse checkout for it. Zone, request and attempt folders may all be whole. A `.` inside a longer path (`a/./b`) is still refused.
- In a whole folder, `ccwuji need` still records the path it is given but changes no checkout, and `ccwuji folder widen` and `folder narrow` answer already-widened or already-narrowed with the paths `["."]`. `need .` and `folder widen .` are refused (exit 3) by name.
- For now a zone folder does not change between sparse and whole in place: `ccwuji folder narrow` of a whole zone folder to a sparse cone, and `ccwuji folder refresh` of a sparse zone folder whose new paths hold `.`, are refused (exit 3) with nothing changed.
- **A zone may have no paths.** `ccwuji init --zone app=`, with nothing after `=`, gives the zone no paths. Its folder holds the top-level files only. An empty path among others (`a,,b` or `a,`) is still refused, and a request still needs at least one path.

### Saving

- A request folder made with `.` has no path outside its request: `ccwuji save` commits root files and new top-level folders there.

## 0.8.0

**A conflict resolved once is resolved again on its own.**

### Joining

- **Remembered resolutions.** `ccwuji resolve` records each file it resolves under the three versions that conflicted (base, ours and theirs), in `<git common dir>/wuji/resolutions/`. A later join of a request or `ccwuji folder release`, or the rest of that join's replay after the next resolve, fills a conflicted file whose three versions match a record with the remembered contents instead of stopping on it.
- A file added on both sides or deleted on one has no record and stays conflicted, a resolution that deletes the file records nothing, and a record whose contents git has since pruned is ignored, never an error.
- Only a request's own join reads the records. `ccwuji absorb`, the zone moves after a publish and `ccwuji squash --fix` or `--without` read none, so a landing never fills a conflict from them. `ccwuji undo` of a resolve leaves its records, so the next join fills the same files again.

## 0.7.0

**A zone's squash can take one fix, or leave out work that waits.**

### Landing

- **`ccwuji squash <zone> --fix <request>`** makes the squash that is out again from its own source with that request's fix folded in, once the request has joined the zone. It prints `folded <request> into <change ID>`. When the zone had to be put in a new order for it, it also names the zone's move, and `--json` gives it as `zone_move`.
- **`ccwuji squash <zone> --without <request>...`** squashes the zone's joined work less the named requests, which are held back above the squash's source while they wait on another zone. It prints `held back <request>, ...`.
- Either way, a commit that cannot be put in the new order is a conflict (exit 1) that names the commit, its request and its files, and says which squash to make instead. A request that has not joined the zone, a landing in flight, or a merge inside the zone refuses (exit 3) with nothing moved. No evidence carries over to the new squash: review it again.

## 0.6.0

**An evidence item can name alternatives, and a repository's own merge attributes count.**

### Evidence

- **An item with alternatives.** Each value of `ccwuji init --require-land`, `--require-publish` and `--require-hotfix` is an item: one name, or names joined by `|` (`--require-publish 'ccjin-proven|g7-passed'`), and the item holds when any one of its names is recorded. Each name is checked as before, and an empty name is refused, naming the flag and the item. A refusal and `ccwuji evidence list` read such an item as `one of <a>, <b>` and separate the items by `; `; a rule of plain names reads as before. `--json` keeps each item as written.

### Merges

- **`$GIT_DIR/info/attributes` counts.** A join, a squash, would-merge and a landing read merge attributes as git does, with the repository's `info/attributes` above the commit's `.gitattributes`, the same from every folder. A `merge=union` rule kept there, out of the tree, holds for every merge Wuji makes.

### Attempts

- **An attempt folder whose branch is gone still counts.** `ccwuji absorb` and `ccwuji folder release` refuse while it is there, as `ccwuji join` does, naming it; next: keep or drop the attempts.

## 0.5.0

**What a harness needs to run its agents on Wuji: requests as partners, a fix published on its own, and absorb.**

### Agent verbs

- **`ccwuji absorb`**, the seventh agent verb, folds the folder's unsaved fixes into the request's own commits that last touched those lines. A change with no single home is left unsaved and named, and nothing is moved when nothing can be folded. A commit of the request with more than one parent, or attempts of the request still open, refuse it with nothing changed. It is refused in an attempt folder, and `ccwuji undo` takes it back as it takes back a save.

### Folders and partners

- **A partner can be an open request.** `ccwuji folder request ... --with <zone>/<request>` and `ccwuji join --with <zone>|<zone>/<request>...` name another zone's open request as a partner. Its side is that request's branch tip, or its zone's tip once it has joined or gone, which the answer names (`--json`: `as_zone`). `ccwuji join --with` lets the harness name the partners a join merges with.
- **`ccwuji folder refresh <zone folder> --with <zone>...`** puts a zone folder on a merge of its zone with each named partner zone, for one run of the zone's tests; a plain `ccwuji folder refresh` brings it back.
- **`ccwuji folder release <request folder>`** takes a request off its partners and onto its own zone, for a landing set that ends or drops it. Its next join is a plain one (next: `ccwuji join`).
- **`ccwuji folder widen <folder> <path>...` and `ccwuji folder narrow <folder>`** add paths to a folder for a run and set it back, without recording a need.

### Landing

- **`ccwuji publish-hotfix <commit> [--no-push]`** publishes one fix whose only parent is the origin's tip, proven by the evidence rule's own `hotfix` list (`ccwuji init ... --require-hotfix <name>`), outside the landing. A landing in flight stays and lands again on the new origin. `ccwuji after-publish --move <zone>...`, with no published zone, then brings the named zones onto it.

## 0.4.0

**The program is `ccwuji`, and a repository moves to Wuji's names on its own.**

- **One program, `ccwuji`.** The earlier `mr` and `mortar` programs, the short-name link and `--short-name` are gone. `ccwuji --version` prints `ccwuji <version> <commit>`. `ccwuji install` places `ccwuji` only and leaves an earlier install alone.
- **Wuji's names in the repository.** State lives in `<git common dir>/wuji/`, a folder's record and a paused join in `wuji-folder.json` and `wuji-join.json`, the hidden refs under `refs/wuji/` and backups under `refs/wuji-backup/`. New commits carry `Wuji-Change-Id`, `Wuji-Request`, `Wuji-Zone` and `Wuji-Squash-Of`.
- **No step by hand for a repository used by 0.3.0.** The first `ccwuji` command that opens it moves the state folder and its files, rewrites the guard hooks Wuji wrote, then moves the refs, in that order; a kill part way is finished by the next command. Commits made before keep their `Mortar-` trailers and are read as the same. With both an old and a new state folder present, the command refuses and changes nothing.
- **New exit codes.** 0 done (or already done), 1 conflict, 2 usage or configuration (a command line that cannot be read, a command run outside a git repository, or a config that is missing or cannot be read), 3 refused, 4 busy, 5 failure. Up to 0.3.0 a refusal exited 1, a conflict 2, busy 3 and a usage error 4: a script that reads the exit code needs the new numbers. `ccwuji help` lists them.

## 0.3.0 — 2026-11-23

**Landing gains a message, a withdraw and a local-only publish; request folders share build output.**

### Landing

- **`ccwuji squash <zone> --message <text>`** puts your text first in the squash's commit message, before the list of requests and Wuji's trailers, and Wuji still reads the squash back. A re-squash with a message keeps the squash's change ID; the same message again is already squashed. An empty or blank message is a usage error and writes nothing. Without `--message` the squash is made as before.
- **`ccwuji withdraw <zone>`** takes back a zone's squash before it lands: it deletes the squash ref and names the commit and change ID it withdrew (`--json`: `withdrawn`). A repeat has nothing to withdraw and exits 0. A squash already in the origin branch is refused, as is the landing in flight, whose step is `ccwuji back-out` first. The next squash draws a new change ID.
- **`ccwuji publish --no-push`** moves only the local origin branch to integration and removes the squash ref: no push, and nothing is fetched. If the local origin moved meanwhile, the landing is put back onto it to land again. While an earlier publish's push is still open, `--no-push` is refused and a plain `ccwuji publish` finishes it. `--json` on either form carries `pushed`, true only when this publish's push was confirmed.

### Folders

- **A new request folder gets its zone folder's build output as copy-on-write clones** (clonefile(2), never a byte copy): each configured build dir in the zone folder is cloned into the request folder, with the same files. The answer names each build dir not shared and why: the zone folder has none, the request folder already has it (a repeat, which keeps the request's own changes), or the clone was refused, as for a build dir that is a symlink or sits under one, or when no zone folder of the zone is found. A dir not shared never fails `ccwuji folder request`. `--json` adds `build_output`, one `{dir, outcome, why}` per build dir. Zone and attempt folders are made as before.
- **`ccwuji folder refresh <zone folder path>`** sets a zone folder's paths to the zone's paths in the config and brings the folder to the zone branch's tip, so a zone's tests can run between publishes. A repeat changes nothing. It refuses a request or attempt folder (step: `ccwuji join`), an edit that the move would overwrite (the edit is kept), and a zone the config no longer names (step: `ccwuji init --replace`).

## 0.2.0 — 2026-11-21

**Clearer answers: a re-review that says when the patch is the same, a disk report that says which folders hold work, and refusals that name the fix.**

### Landing

- **`ccwuji rereview` says when the patch is the same.** When the new squash carries the same patch as the reviewed one (the same tree and parents, or equal patch IDs against their first parents), the outcome is `same-patch` and `--json` carries `"same_patch": true`. Its next step leaves it to the caller to decide whether the review still holds on the new base. A squash whose patch changed is answered with only what changed, outcome `rereviewed`, `same_patch` false.

### Upkeep

- **`ccwuji disk` says which folders hold work.** Under each folder's size it shows the folder's unsaved tracked and untracked files, and whether its request has joined its zone: yes, no, or unknown with the reason. `--json` adds `holds`, one entry per folder with `tracked`, `untracked`, `joined` (true, false or null) and `no_joined_answer`. A folder whose joined answer cannot be read is shown as unknown and does not stop the report, and `ccwuji disk` still removes nothing.

### Refusals

- **`ccwuji join` refuses a folder whose HEAD is detached, or whose branch has no commit yet, with the step that fixes it** (exit 1), and so do `ccwuji resolve` and `ccwuji need` for a branch with no commit yet. They used to fail (exit 5) and ask for a repeat that could not succeed. In an attempt folder whose branch has no commit yet, `ccwuji status` names the attempt's branch as its step.
- `ccwuji status` and `ccwuji need` give a failed read of a request's branch in Wuji's own words.

### Fixes

- **`ccwuji save` with a formatter snapshots the folder once,** as `ccwuji join` does. An edit made outside Wuji between the formatter's snapshot and the save is no longer folded into the save.
- **`ccwuji guard install` writes its hooks and `guard.json` through a temporary file it creates fresh** under a drawn name, so a link planted, or a file left by a crash, at a temporary name is never written through or reused.

## 0.1.0 — 2026-11-20

**The first public version.** Wuji writes version-control history for teams of coding agents with plain git: it runs `git` as a program, keeps no store of its own, and every folder it makes is an ordinary git worktree.

### The agent verbs

- **Six verbs for an agent:** `ccwuji status`, `ccwuji save "<sentence>"`, `ccwuji join`, `ccwuji resolve`, `ccwuji need <path>` and `ccwuji undo`. They take no folder or name argument: the folder says who is asking.
- **No staging and no branch names.** `ccwuji save` keeps the folder's work as one commit with the sentence as its subject.
- **Unsaved work is never a refusal.** `ccwuji join` saves it first.
- **A join that meets a moved zone rebases** the request onto it and stops, so the tests can run again before the next `ccwuji join`.
- **Conflicts are resolved in the folder.** A conflicted join lists the files and moves no branch beyond the save of any unsaved work. `ccwuji resolve` writes them into the folder with markers, and finishes the rebase once they are fixed.
- **Undo for an agent's own steps:** its last save, or the last rebase or resolve step of a join. The folder as it stood is kept in a snapshot first. A join that has already moved the zone is not the agent's to undo.

### Folders

- **A folder per zone and per request,** each a sparse git worktree holding only its own paths and the files at the top of the repository.
- **`ccwuji need <path>`** adds a path to a request's folder and records a path outside the request's own as a gap.
- **Attempt folders:** several tries at one request side by side, then keep one or drop them all.
- **A free-disk floor.** Wuji refuses to make a folder when free disk is under the floor (10 GB unless set).

### Saving

- **Change IDs.** A request keeps one change ID across its saves, and a zone's squash keeps one across re-squashes, carried in commit trailers.
- **A size cap for new files** (5 MiB unless set). A new file over the cap is left out and listed, not refused.
- **An optional formatter** runs over the changed files at each save, join and snapshot, under a timeout. A formatter that fails or runs too long is reported and the save goes ahead.
- **Snapshots:** `ccwuji snapshot` keeps a folder's state on a hidden ref without a commit on its branch. Build output (`target`, `node_modules`, `.build`, and any folder named with `--build-dir`) is left out.

### Landing

- **`ccwuji squash <zone>`** makes a zone's joined work one commit on the current origin.
- **`ccwuji would-merge`** says whether a squash would merge into integration, without merging.
- **`ccwuji rereview`** shows only what changed between a reviewed squash and a new one.
- **`ccwuji land`, `ccwuji back-out`, `ccwuji publish`:** one landing at a time. Integration moves to the squash, or to a merge of it; a failed test puts integration back; a pass pushes it to the remote and moves the local origin. A remote that someone else moved meanwhile is fetched and the landing is put back onto it to land again.
- **`ccwuji after-publish`** brings the other zones, and their folders, onto the new origin.
- **The origin branch only moves forward,** and a reviewed squash commit is never rewritten.

### The guard

- **`ccwuji guard install`** adds two git hooks that refuse any move of the origin and integration branches, and any push of them to the configured remote, that Wuji did not make.
- It never overwrites a hook it did not write, and it fails closed when it cannot read its input or its config.

### The operation log, locks and recovery

- **Every move of a branch, a snapshot ref or a squash ref goes through an operation log** that records who asked and why, the old value and the new. `ccwuji log` lists it; `ccwuji restore` sets refs back as of an operation. The copies a fetch leaves under Wuji's own hidden refs are not in it.
- **Every such move names the value it expects to replace,** so two movers cannot overwrite each other.
- **Locks:** one per zone for joins, one for landing, one for folder work. A lock whose holder on the same machine has died is taken over.
- **A killed run is settled by the next one.** Repeating the command finishes the work once.

### Upkeep

- **`ccwuji overlap <zone>`** names the open requests that change the same paths, before anyone joins.
- **`ccwuji disk`** reports what each folder, the object store and the refs cost; **`ccwuji sweep`** deletes the refs finished work leaves behind and, with `--idle-days`, clears the build output of idle folders.
- **`ccwuji backup` and `ccwuji restore-backup`** mirror a machine's in-flight branches, snapshots and squashes to the remote and bring them back.
- **`ccwuji bisect`** names the landing that broke a test, running the caller's command at each step in a throwaway worktree.

### Output

- **Every verb ends with `next:`,** the one step to take (except `--version`, and the guard hook when it allows a move). A refusal says why, who owns the thing in the way, and what to do.
- **`--json`** on any verb gives one JSON object with the outcome, the exit code and the next step (`--version --json` prints its own object, and `ccwuji --json guard-hook` prints nothing when it allows a move).
- **Fixed exit codes:** 0 done, 1 refused, 2 conflict, 3 busy, 4 usage, 5 failure.

### Install and help

- **`ccwuji install`** places the program in `~/.local/bin` and offers a skill file for Claude Code, Codex and Cursor. **`ccwuji uninstall`** removes exactly what install placed.
- **`ccwuji --version`** prints the version and the commit.
- **`ccwuji help`** lists every verb; `ccwuji help <verb>` and `ccwuji <verb> --help` show one verb's usage.

### Known limits

- Unix only. Wuji is built from source; there are no packaged releases.
- Needs `git` 2.46 or newer: the guard reads symbolic-ref writes from git's reference-transaction hook, which older git does not pass to it.
- Licensed under the MIT License; see [`LICENSE`](LICENSE).
- The guard stops accidental moves of the protected branches. It is not a defence against someone who can write to the repository's git folder. See [`SECURITY.md`](SECURITY.md).
- `ccwuji disk` and `ccwuji sweep --idle-days` measure and clear the folder named `target` only, whatever `--build-dir` names.
- A relative `core.hooksPath` is read from the top of each worktree, so the guard does not cover a worktree whose path leads to a folder without the hooks.
