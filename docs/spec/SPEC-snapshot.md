# SPEC snapshot

Snapshots are taken at the end of every agent turn and before every gate; build output is never saved. From wave 3
it depends on wuji-types and wuji-api only (below).

## Wave 3: snapshot over the traits (ADR 0122)
- **What snapshot is.** The logic: when to snapshot, the size cap, save, the formatter's verdict, commit named paths.
  It reaches git through the git traits, the op log through LogOps, the disk through FileSystem and the formatter
  through Runner (SPEC-api). It holds no `std::fs`, `std::process`, clock or `windows-sys` call, and depends on no
  gitio or oplog.
- **Git.** Each function that takes `git` takes `&G`, `G: ?Sized` bound by the traits it calls: GitRepo, GitRefs,
  GitObjects, GitHistory and GitFolder.
- **The op log**, as SPEC-folders "Wave 3" says: `log: &L`, `L: LogOps`.
- **The formatter.** run_formatter_child, the job object (job, job_start, job_drop, job_terminate, resume_threads),
  kill_process_group and peek_exit_call move into wuji-system as Runner. run_formatter keeps what it decides
  (which program, its arguments, the limit, what its answer means for the snapshot) and calls `runner.run`.
  run_in_group, which land's bisect also calls to run each probe, takes the Runner as its first argument:
  `run_in_group(runner, program, args, folder, limit) -> GroupRunEnd`. land passes in the Runner its own caller
  gives it, so snapshot depends on the Runner interface and never on a real
  process runner (house rule 3).
- **The disk.** file_size, symlinked_ancestor, named_path_excludes and commit_paths' reads go through FileSystem's
  entry and list.
- **Argument order.** `git`, then `log`, then `fs`, then `runner` where it runs the formatter, then the arguments
  as before.
- **No path forms**, as SPEC-folders "Wave 3" says.
- **Tests.** snapshot's own tests reach git only through git-memory, the op log only through LogMemory, and the
  disk and the formatter only through system-memory. Hooks and signing (commit_with_hooks) are gitio's own tests;
  a formatter that times out with children of its own is wuji-system's; save end to end is the program's.

## Wave 4: snapshot for land (ADR 0132)
- **SnapshotOps.** snapshot gives land the trait SPEC-api defines: `snapshot::Snapshot::new(git, fs)` implements it,
  its one method a call of commit_paths. commit_paths stays public for cli until its wave.
- **What moves to wuji-types.** GroupRunEnd, CommitPathsOutcome, CommitPathsFailure and CommitPathsError, with the
  pure decide_group_run_end, FORMATTER_STDERR_CAP and outside_path (SPEC-api). snapshot re-exports them under
  today's names until the set after wave 4 that removes every re-export (SPEC-api "The re-export", ADR 0141). run_in_group stays here for the formatter; land's bisect no longer calls it.
- **The stand-in.** snapshot-memory's SnapshotMemory, in this zone (SPEC-api). snapshot's tests run the
  snapshot_ops suite on Snapshot over git-memory and system-memory, and snapshot-memory's run it on
  SnapshotMemory.

## Wave 5: snapshot for verbs (ADR 0142)
- **SnapshotOps grows by what verbs calls** (SPEC-api "Wave 5", its SnapshotOps table): save, save_from_snapshot,
  snapshot_folder, snapshot_folder_formatted, folder_saved_state and saved_paths, beside wave 4's commit_paths.
  Each is one call of the function on `Snapshot`, made by `Snapshot::new(git, log, fs, runner)` from wave 5, with
  the log bound by LogOps and the runner by Runner. run_in_group stays out of the trait.
- **What moves to wuji-types** (SPEC-api, wuji-types "wave 5"): the pure snapshot_ref_name, refused_paths,
  refusing_pattern, sentence_refusal and left_out_by_folder, DEFAULT_SIZE_CAP, and the types verbs names. snapshot
  imports them from wuji-types.
- **SnapshotMemory** answers each new method from what the test set, as it answers wave 4's (SPEC-api).
- **Unchanged.** Every snapshot function's behaviour and snapshot's own tests.

## WO-snapshot-1: take a snapshot
- No snapshot form takes a `Git`: each is given the folder, which must be the folder's top, and runs git there.
- `snapshot_folder(folder, &SnapshotTarget{zone, request, actor}, extra_folders, size_cap)`: the caller (cli, land)
  reads the folder record and passes the target; snapshot reads no folder record. The caller runs oplog
  recover and holds the lock around the call; snapshot takes none. gitio snapshot_tree_excluding from
  the folder's HEAD tree (`.gitignore` honoured; the folders `target`, `node_modules`, `.build` and the caller's
  `extra_folders`, each a folder name left out at any depth; SPEC-gitio "Step 2"). cli passes the config's
  `build_dirs` as that list. The folder's own index is untouched, and snapshot itself changes no file; only
  snapshot_folder_formatted's formatter (WO-snapshot-4) rewrites files, before the snapshot.
- If the tree equals the last snapshot's tree: nothing written, the existing one returned (repeat-safe).
- Otherwise commit_tree with parents [HEAD, previous snapshot if any], message `snapshot`, trailers
  Wuji-Request/Wuji-Zone; ref `refs/wuji/snap/<zone>/<request>` moved through oplog apply.
- **A checkout's target** (ADR 0171). SnapshotTarget, in wuji-types, is an enum: `Request {zone, request,
  attempt: Option<u32>, actor}` (every target today) and `Checkout {branch, actor}`, where `branch` is the
  checkout's full ref name, as its record holds it (SPEC-checkouts). For a Checkout target:
  - The ref is `refs/wuji/checkout-snap/<branch name>`, the branch name without `refs/heads/`. It is kept in its own
    namespace so no zone or request name can collide with it. snapshot_ref_name answers it.
  - The snapshot commit's message is `snapshot` with no trailer. save's commit carries none either (SPEC-checkouts
    "save", ADR 0170).
  - Everything else is as above: the tree, the repeat, the parents, the op, and folder_saved_state.
  - `folder remove` of a checkout deletes its snapshot ref with its branch, as a request folder's removal does
    (SPEC-checkouts "Upkeep in a checkout"). Where that removal keeps the snapshot, its commit is kept at
    `refs/wuji/kept/<branch name>/<op id>/snapshot` (SPEC-checkouts "What remove keeps for a checkout", ADR 0173). `uninit` deletes it with every ref under `refs/wuji/`.
- `folder_saved_state(folder, &SnapshotTarget, extra_folders, size_cap) -> SavedState{saved, tree, refused}`: `saved`
  is whether the folder's current tree, built as snapshot_folder builds it with no formatter, equals its last
  snapshot's, false when there is no snapshot ref yet; `tree` is that tree; `refused` the files the cap left
  out. It writes tree objects but moves no ref and logs no op.
- `left_out_by_folder(paths, extra_folders) -> Vec<path>` (ADR 0092): of the paths given, those that lie under a
  folder snapshot_folder leaves out at any depth: `target`, `node_modules`, `.build` or one of `extra_folders`. A
  path is under such a folder when a run of its parts before the last equals that name's parts, as gitio's
  `Exclude::Folder` matches: a name may have several parts (`build/out`), and an empty name matches nothing. The
  list is in the order given, each path once. It is pure: no git and no file read. It is the one place that list of names lives, so
  status and the snapshot always agree. ZUT: a path at the top and one nested under each name, a file named
  `target` that is not under a folder of that name, an extra folder of one part and one of two (`build/out`, matching
  `x/build/out/y` but not `build/y/out/z`), and an empty extra folder matching nothing.

## WO-snapshot-2: size cap
- A file new against HEAD and over the cap (default 5 MB; caller sets) is left out of the snapshot and listed in
  the result as refused, with the cap. Files already in HEAD are never refused. A refused file is left out as one
  exact path (SPEC-gitio "Step 2").
- "New" means not in HEAD: a file not in HEAD that is renamed, or grows past the cap, is refused and drops out of the
  next snapshot, listed.
- folder_saved_state applies the same cap: it compares the capped tree, so a folder whose only change is a refused file reads
  saved, and the refusals are always reported in the outcome, never silently.

## WO-snapshot-3: save
- `save(folder, target, sentence, extra_folders, size_cap, rule) -> SaveOutcome` (and `save_from_snapshot(folder,
  target, sentence, built_on, snap, rule) -> SavedWithSnapshot`, `rule` the SaveRule below, for a caller that
  already took the snapshot under the same lock, `built_on` being the HEAD it read after that snapshot: the
  parent, the change ID's source, and BranchMoved when the branch is no longer there): snapshot_folder, then a
  commit on the folder's branch with that tree, parent HEAD, the sentence as subject, trailers Wuji-Change-Id (the
  request's), Wuji-Request, Wuji-Zone; branch moved by oplog apply; then the folder's index set to the new
  HEAD (gitio set_index, files untouched).
- The change ID lives on the request's own commits: save reads HEAD's trailers; when HEAD's Wuji-Request
  and Wuji-Zone are the target's, it reuses HEAD's Wuji-Change-Id; otherwise (HEAD is the zone's tip or another
  request's commit) it makes a new one. A HEAD of this request with no Wuji-Change-Id is an error, not a new ID.
- Nothing changed since HEAD: no commit and no branch move, says so (the snapshot ref still moves when the tree
  differs from the last snapshot, as snapshot does); the index is still set to HEAD's tree (set_index),
  which repairs an earlier save whose branch moved but whose index step failed (IndexNotSet) (WO-snapshot-3b).
- The sentence is the commit subject: one non-blank line; a blank or multi-line sentence is refused, not rewritten.
- No staging, no branch names asked for.
- **The save check** (ADR 0031): save and save_from_snapshot take a `SaveRule {allowed: [path], named: [path],
  refuse: [pattern]}` from the caller (cli builds it: the record's work-order and needed paths, `--path`, the
  config's `save_refuse`). After the snapshot and before any commit, each path whose entry differs between the
  snapshot's tree and the tree of the commit the save is built on is checked as SPEC-cli 02 says. That commit is
  HEAD as save reads it, and `built_on` for save_from_snapshot, which is not HEAD when the branch has moved. Any
  failing path is `SaveError::PathsRefused {paths: [{path, why}]}`: no commit, no branch move, no save op, the index
  as it was, the snapshot ref kept. The check runs before the branch is looked at, so when both apply PathsRefused
  is the answer, not BranchMoved. `allowed` empty means the caller has no record to check against (a zone folder),
  or a record whose work-order paths hold `.`, the whole tree (SPEC-cli 02), and only the pattern check runs. A path
  is at or under an `allowed` path when it matches it part by part, as given (`srcx/f` is not under `src`); `allowed`
  needs no `.` handling, since a folder record never holds a `.` part other than a lone `.` (SPEC-folders
  WO-folders-1), and `./src` in a record is not a state Wuji writes (ADR 0062).
- **Named paths only** (ADR 0058). `named` not empty: the commit's tree is the built-on commit's tree with only
  the named paths, and what is under a named folder, taken from the snapshot's tree (added, changed or removed).
  Only those are checked; every other path is neither checked nor committed. Each passes the outside check, being
  named or under a named path. The pattern check passes only a path named exactly: a path under a named folder
  still meets `refuse` (ADR 0075). The index is
  set to the new HEAD as always, files untouched, so the rest reads as unsaved. No named path differs: Nothing
  changed, as above. `named` empty: the snapshot's whole tree, as before; join and absorb pass none. A named path's
  `.` parts are dropped before it is matched (ADR 0062), so `./src` and `src/.` name `src`, and `.` names the whole
  tree: every changed path is committed that the pattern check passes, and none is held to the outside check.
- **What was saved:** a written save's outcome carries `saved: [{path, change: Added | Modified | Deleted}]`, the
  diff of the new commit's tree against the tree of the commit it was built on (its parent), in path order; empty
  when nothing was written. The outcome's `tree` is the snapshot's tree. With no named paths that is the commit's
  tree; with named paths it is not, and the commit's tree is read from `commit`.
- **The check's two parts are public** (ADR 0049; for `ccwuji absorb`, SPEC-cli 02), so a caller checks paths as
  save does without saving: `saved_paths(git, head_tree, tree) -> Result<Vec<SavedPath>, SnapshotError>`, each path
  whose entry differs between the two trees with its change, and `refused_paths(rule, saved) -> Vec<RefusedPath>`,
  the ones the rule refuses with why. Both are save's own, exported as they are; save is unchanged.
  `refusing_pattern(refuse, path)` is public too (ADR 0057): the pattern in `refuse` that refuses `path`, as
  written, or None; the last matching pattern decides, and a negated pattern unrefuses. A caller passes the
  `save_refuse` list or the config's `receipts` list (SPEC-join WO-join-1 "Receipts"); it reads no config. It
  gives the pattern, not a yes or no: a caller building join's path matcher takes `is_some`.

## WO-snapshot-4: formatter
- `snapshot_folder_formatted(folder, target, extra_folders, size_cap, formatter)`: the entry point that runs a
  formatter command given by the caller (None: none, as snapshot_folder) on the changed files only (paths from
  status_paths), then takes the snapshot. A formatter failure does not stop the snapshot; it is listed.
- The caller must set a timeout: it is required, with no default and no "no limit". The formatter starts as the
  leader of its own process group; past the timeout the whole group is killed, so nothing it started outlives the
  limit or writes into the snapshot. It is listed as failed (timed out) and the snapshot goes ahead
  (WO-snapshot-4b, 4c). On Windows, which has no process group, the formatter starts in a job object of its own and
  past the timeout the whole job is ended, so there too nothing it started outlives the limit (SPEC-platforms On
  Windows 3, ADR 0029).
- All paths go in one argv, unbatched: too many paths fails the spawn, listed as a formatter failure naming the
  cause, and the snapshot goes ahead.
- Conflicted paths are never formatted: a formatter must not rewrite conflict markers; resolve (WO-join-3) owns
  them.

## WO-snapshot-5: commit named paths
- `commit_paths(folder, parent, paths, message) -> Result<CommitPathsOutcome::{Committed{commit, tree} | Same}, CommitPathsFailure::{Paths(CommitPathsError) | HookRefused(HookedCommitRefusal)}>`
  (the failure as "Commit hooks" below), `folder` the folder's top as for save. The shared step under
  `ccwuji commit-files`: land's commit_files_with_commit_hooks wraps it for the integration folder, cli for a zone
  folder. Objects only: snapshot moves no ref and writes no op; the caller holds the lock and its
  op moves the branch.
- The tree is `parent`'s tree with the named paths taken as the folder has them on disk: added, changed, or removed
  when gone. Every other path keeps the parent's content, whatever else is changed in the folder. The commit has
  the one parent and the caller's message, and is not snapshot's ref form (no snapshot ref moves).
- The named paths already as `parent` has them: Same, no commit. Same may still write loose blobs for the folder's
  other files (it builds the folder tree first); they are unreferenced and git's gc reaps them.
- The folder's index takes the named paths' new entries (gitio set_index); other entries are unchanged in content.
  The caller's op moves the branch after the call returns: until it does, or if it fails, the named paths read
  staged against HEAD, and a repeat of the verb redoes both. A commit written with the index step failed is
  IndexNotSet, naming the commit; the caller moves no ref on any error.
- Refused before any git run, nothing written: an absolute path, a `..` part, a path through a symlink. Refused by
  git: a path ignored by git (NotAdded), a path list gitio's tree_with_paths_answered refuses. Its Unreadable (an
  answer from git that gitio cannot use), and a path that is not UTF-8, which it answers as a Git failure, are
  CommitPathsError::Git, with no commit, ref or index change (ADR 0014). Neither the size cap nor the
  build-output excludes apply: the caller names its paths (WO-snapshot-1 and 2 are folder snapshots, not this).

## Commit hooks (the names as built, ADR 0010)
- save and save_from_snapshot are the save entry points. They make the save
  commit through gitio commit_with_hooks (SPEC-gitio "Commit hooks") on the saved tree and the built message, so the
  folder's pre-commit and commit-msg hooks run first, as under git commit; a save that writes no commit runs none.
  The commit message is the one commit-msg leaves. When the hook dropped or changed Wuji-Change-Id, Wuji-Request
  or Wuji-Zone, they are added again and the commit is made again with commit_tree; the hooked one is left
  unreachable. A refusing hook is SaveError::HookRefused, carrying gitio's HookedCommitRefusal: no save commit, no
  branch move, no save op, the index as it was; a snapshot step that wrote keeps its snapshot ref and op (the
  hookless safety copy ccwuji snapshot makes). Every other error is SaveError::Snapshot, carrying the SnapshotError.
  SavedWithSnapshot carries no snapshot_written: ccwuji join reports no snapshot move.
- commit_paths is the named-paths step with the hooks. Same runs none; otherwise the commit is made through gitio
  commit_with_hooks and carries the message commit-msg leaves, and a refusing hook is CommitPathsFailure::HookRefused,
  carrying the HookedCommitRefusal, with no commit written and the index untouched. Other errors are
  CommitPathsFailure::Paths, carrying the CommitPathsError.
- snapshot_folder and snapshot_folder_formatted run no hooks; every save and named-paths commit goes through a hooked
  entry point (the hookless ones removed).

## Reading the folder is git's (decided, not a gap)
Every save, snapshot and commit_paths reads file contents through gitio snapshot_tree_excluding (ccvcslib q57), which
runs `git add --sparse -A`, and
git reads the worktree as it does for every git user. git lstats a file, then opens it by path. A process of the
same user writing inside the folder can swap an ancestor folder for a symlink between those two calls. git then hashes
a file from outside the folder under the inside path.
- **Not closed.** That writer can already copy the file into the folder itself, as the same user. SECURITY.md "Your
  machine is the boundary": Wuji adds no access control between processes of one user. The same holds
  for folders' clone race.
- **What snapshot does do.** It refuses a path through a symlink that is in place (commit_paths' ancestor check).
  git's own walk never follows a symlinked folder.
- **Not chosen:** a descriptor walk with a gitio hash-given-bytes step. Wuji would then read the worktree itself
  and re-implement `git add`. Its promise is plain git.
- **Paths outside a sparse cone.** The read starts from a base tree: HEAD for save and the snapshots, the caller's
  parent for commit_paths. A path of the base outside the folder's sparse cone, on disk or not, keeps the base's
  content in the snapshot tree and in the save or named-paths commit, and is never taken as deleted or changed. After
  a merge HEAD is the merge commit, so such paths keep the merged content. The rule is gitio's (SPEC-gitio
  snapshot_tree_excluding).

## Tests
ZUT: exclude list building, cap decision, parent choice and the no-change decision as data.
RIT (Nagatha): a sparse folder snapshots without touching its index; an unchanged folder writes nothing;
a new 6 MB file is refused and listed; save leaves `git status` clean.
