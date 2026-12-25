# SPEC join

From wave 3 it depends on wuji-types and wuji-api only (below); folders' move and snapshot's folder_saved_state
still come through the caller. Join stops after a rebase.

## Wave 3: join over the traits (ADR 0122)
- **What join is.** The logic: replay, join, resolve, overlap, remembered resolutions, partner merges, absorb. It
  reaches git through the git traits, the op log through LogOps and the disk through FileSystem (SPEC-api). It holds
  no `std::fs` call, and depends on no gitio or oplog.
- **ReplayGit and ReplayGitFake go.** Each function over ReplayGit takes `&G` bound by the git traits it calls
  instead: GitRepo, GitRefs, GitObjects, GitHistory, and GitFolder for write_blob_paths. The fake's tests move onto
  git-memory, and ReplayGit, ReplayGitFake, GitReplayGit and the fake's call records are deleted.
- **The op log**, as SPEC-folders "Wave 3" says: `log: &L`, `L: LogOps`.
- **The disk.** The paused state (wuji-join.json), the remembered resolutions and read_marked_files go through
  FileSystem: join keeps the JSON, the names and the marker rule, and calls read, write_whole, entry and remove_file.
  The paths are those this spec gives. The paused state's path has one public home:
  `join_state_path(git_dir: &Path) -> PathBuf`, answering `<git_dir>/wuji-join.json`. cli asks it for that path
  and keeps no copy of the name (house rule 1). It reads no disk.
- **Argument order.** `git`, then `log`, then `fs`, then the arguments as before.
- **No path forms**, as SPEC-folders "Wave 3" says.
- **Tests.** join's own tests reach git only through git-memory, the op log only through LogMemory and the disk only
  through system-memory. What git-memory cannot hold goes to its owner:
  - a line-by-line merge (git-memory merges path by path, SPEC-api), the merge rules by path (gitio::Git's own,
    WO-join-5's union tables), and git's native replay: gitio's tests, or the program's end-to-end tests where the
    case is join's own;
  - a join, resolve or absorb end to end, and a scenario that kills a child process mid-run with its worker: the
    program's end-to-end tests, or Nagatha's RIT;
  - `tests/join_rit` (a real repository, the real op log's undo and restore, a real resolve) tests join with the
    op log, the interface between two zones: Nagatha's RIT, moved as it is;
  - a test that asserts which git calls join made (the fake's call records, the shim traces of replay_mapped and
    answer_in_shim): the call order goes, and the test asserts the outcome on git-memory, each path forced as
    join forces it. A condition only a trace showed is restated as its outcome; one about the arguments gitio gives
    git is gitio's own test;
  - join's path forms over their `_settling` twins (join, replay, replay_mapped, replay_mapped_by_id, resolve) go
    in this wave, their callers calling the twins, as SPEC-layers "A crate not yet converted" says of every path
    form.

## Wave 4: join for land (ADR 0132)
- **JoinOps.** join gives land the trait SPEC-api defines: `join::Join::new(git, fs)` implements it, each method one
  call of the function it names. The functions stay public for cli until its wave.
- **What moves to wuji-types.** Receipts, Settled, MappedCommit, MappedReplay, ReplayResult, JoinError,
  JoinRunError, MarkedFile and OpenRequest, with JoinError's and JoinRunError's impls, and the two checks a replay
  makes first, onto_found and tip_found (SPEC-api). join re-exports them under today's names until the set after
  wave 4 that removes every re-export (SPEC-api "The re-export", ADR 0141).
  The marker rule (file_markers, marked_lines) stays in join.
- **The stand-in.** join-memory's JoinMemory, in this zone (SPEC-api). join's tests run the join_ops suite on Join
  over git-memory and system-memory, and join-memory's run it on JoinMemory over git-memory.

## Wave 5: join for verbs (ADR 0142)
- **JoinOps grows by what verbs calls** (SPEC-api "Wave 5", its JoinOps table): one method for each of the 13
  join functions with a git or a file in them that cli's code calls today. Each is one call of the function on
  `Join`. A function that takes a log takes it on `Join` too: `Join::new(git, log, fs)` from wave 5, with the log
  bound by LogOps.
- **What moves to wuji-types** (SPEC-api, wuji-types "wave 5"): the pure recorded_base and tree_refusal, and the
  types and constants verbs names. join's RecordedBase moves as `OpBase`. join imports them from wuji-types.
- **JoinMemory** answers each new method from what the test set, as it answers wave 4's (SPEC-api), with a case of
  its own only for a shape it answers itself.
- **Unchanged.** Every join function's behaviour and join's own tests. release_partners_settling loses its unused
  `zone` argument.

## WO-join-1: replay in the store
- `replay(base, tip, onto)`: gitio replay with `--attr-source=<onto>` when replay_available, else per commit of gitio rev_list(base, tip): merge_tree with
  `--merge-base=<parent>`, `--attr-source=<onto>`, onto the running tip; commit_tree with the original message,
  author and trailers (change ID kept). Both paths read merge attributes from onto, as gitio reads them (SPEC-gitio
  WO-gitio-2, "Merge attributes"): onto's `.gitattributes` and the repository's `info/attributes` among them. So
  does every merge below that reads them from a commit.
  The fallback refuses a commit whose author date is empty, naming it, before commit_tree: the date could not be
  handed back unchanged and the commit would be re-dated silently (WO-join-1c). Clean: the new tip. Conflicted: the commit, the conflicted tree and its
  files. Moves no ref. Messages and trailers are copied as they are; repairing a bad trailer is not replay's job.
- Empty commits, one rule for native replay, the fallback and resolve's continued replay (WO-join-8): a
  commit that becomes empty (its merged tree equals the running tip's, its own tree differs from its parent's) is
  dropped; a commit already empty at its source is kept; a range wholly dropped is Clean(onto).
- **A bridge merge is re-made, every other merge refused** (ADR 0153). A merge commit whose tree equals its first
  parent's tree adds no content of its own. Such a commit is kept for a partner's ancestry. It is a commit already
  empty at its source, so it is kept, not refused. The fallback re-makes it on the running tip with commit_tree:
  - its tree is the running tip's tree;
  - its first parent is the running tip, and its other parents are the original's, unchanged and in order;
  - its message, author (date unchanged) and trailers are kept.

  It merges nothing, so it never conflicts and settles no receipt. replay_mapped maps it like any commit. Every
  other merge commit, and a root commit, on the line the replay walks (below) is refused before any ref moves, as
  before. A merge reached only through a bridge's other parents is never walked, so it is never refused
  (ADR 0155). So no merge is ever a paused commit: a replay pauses only on a conflict, a bridge never conflicts,
  and every other merge is refused before it is merged. A continued replay handed a merge as its paused commit
  (only a hand-edited state can hand it one) refuses it as MergeCommit, as it refuses a root commit as RootCommit,
  and re-makes nothing; no test is owed for that unreachable case. The fallback may already
  have made objects for the commits ahead of it, and those are left unreachable, as git leaves them (ADR 0154).
  gitio's native replay refuses every merge (SPEC-api git-memory "Merges"), so a range that holds a bridge merge
  replays by the fallback.
  - **A range that holds a merge is walked by first parent** (ADR 0154): gitio first_parent_list(base, tip),
    oldest first, in place of rev_list. With no merge in the range that is every commit, so nothing else changes.
    A bridge's other parents, and the commits only they reach, are kept as they are and never replayed, even
    when they also lie inside base..tip. Replaying them would copy the partner's commits, change IDs included,
    into the replayed line beside the originals the bridge still names. The rule holds wherever join's replay runs: join, resolve's continued replay, and land's zone replay
  after a publish with its continue. A zone replay paused before this rule continues across its bridge merges,
  and the resolutions it already staged are kept (SPEC-land 05).
  - **A continue walks first parents too, whatever its saved list holds** (ADR 0155). A pause saved before ADR
    0154 holds a remaining list built by rev_list, which can name a bridge's partner commits. So the caller of
    every continued replay (resolve's continue_replay, and land's zone resolve before replay_mapped_continued)
    reads the line again through continue_line (below), from what every pause saves: the paused commit and the
    tip the paused replay read. replay_mapped_continued takes no tip and reads no line. The continue replays, in the saved
    order, only the saved remaining commits that lie on gitio first_parent_list(paused commit, that tip). The other
    saved commits are a bridge's partner commits: they are not replayed, and the answer names them, one line each,
    `<short id> not replayed: a bridge merge keeps it as a partner's commit`. A pause saved after ADR 0154 holds
    only line commits, so for it nothing is dropped and nothing changes. No base is needed in the state.
  - **A paused commit off that line is refused** (ADR 0155). The paused commit is on the line when it is that tip,
    or when the oldest commit of first_parent_list(paused commit, that tip) has it as its first parent. When it is
    not, the pause stopped on a partner's commit, and resolving it would copy that commit into the line. The
    continue then refuses before any resolved commit is made: exit 3, nothing moved, the state and the folder's
    files kept, the line `<short id> is a partner's commit a bridge merge keeps, so its resolution is not replayed`.
  - **Its way out is a fresh replay from the same tip** (ADR 0155). The refused pause's branch never moved: a
    request's ref is still at its tip, and a zone's `zone/<z>` stays at the tip the pause read (SPEC-land 05). So
    starting the replay again loses nothing, and the fresh replay walks first_parent_list (above), so it never
    reaches the partner's commit. A conflict on a line commit pauses again as any replay does. The answer's next
    names the files the first run wrote and that tip:
    - a request: `put <files> back as <short tip> has them (remove those it lacks), remove <state> by hand, then
      ccwuji join`;
    - a zone: the same, ending `then ccwuji after-publish --move <zone>`, as StateStale's next already ends
      (SPEC-cli 03).

    The resolution staged in those files was the partner commit's, so it goes with them. The partner's commit
    itself is untouched, as the bridge keeps it. No verb removes the state: the next says it, as StateStale's does.
  - **One rule, in join: `continue_line(git, commit, remaining, tip) -> Result<ContinueLine, JoinError>`**
    (SPEC-api, ADR 0155). It reads first_parent_list(commit, tip) and, when that list is not empty, the oldest
    commit's parents (commit_info). It answers ContinueLine {replay, not_replayed} as above, or
    JoinError::PausedOffLine {paused, tip} for a paused commit off the line. It writes nothing. Every continue
    calls it first, before the resolved commit is made: resolve's continue_replay calls it before resolved_commit,
    and land calls JoinOps' continue_line before resolved_commit_of. The continued replay is then given `replay`
    as its remaining, so replay_mapped_continued keeps its arguments. A request's resolve carries `not_replayed`
    in JoinAnswer's Rebased or Conflicted. A git failure while it reads is JoinError's Git failure, as for any
    replay.
  - **The lines are printed once.** A resolve repeated after its continue answers through resume_rebase or
    resume_finish. That covers a last op that was refused, killed, or already applied. Every such repeat answers
    JoinAnswer's Rebased or Conflicted with `not_replayed` empty. It neither reads a recorded list nor works the
    line out again: the first run printed the lines, and the repeat only finishes the op the first run built.
    Neither JoinState nor the op's values record the list. This is the rule SPEC-land 05 gives a repeated zone
    resolve ("The not-replayed lines are printed once").
- Native replay is used only where it keeps that rule (ADR 0015). git 2.46.0's replay keeps a commit the replay made
  empty; git 2.56's drops it. So after a clean native replay, join counts the empty commits (tree equal to its
  first parent's, as the fallback's `--merge-base=<parent>` reads it) in what replay made and in the source range. More in the result means replay kept one it made empty:
  join leaves that result unused (replay moves no ref, so its commits are unreachable) and replays the range with
  the fallback. A join then gives the same history on every git at or above the floor.
- `replay_mapped(git, base, tip, onto) -> MappedReplay { result: ReplayResult, mapped: Vec<MappedCommit { source,
  replayed }> }` (WO-join-8): always commit by commit (native replay prints only the tip and cannot map
  a drop; no guessed mapping). Oldest first; each commit maps to the running tip after it; a dropped commit
  to the previous tip, or onto. Clean: the last entry's replayed is the tip; an empty range: Clean(onto), no
  entries. Conflicted: only the commits before the conflicted one are mapped. Checks onto first; a missing tip is
  TipMissing. Writes objects, moves no ref. replay and replay_mapped give the same trees, messages, authors and
  chain; identical commit ids are not promised.
- `replay_mapped_by_id(git, base, tip: &Oid, onto) -> Result<MappedReplay, JoinError>` (ADR 0050): replay_mapped
  with the tip given by its commit id, for a commit no ref names. No ref is read; a tip id that names no commit is
  TipMissing with that id. Everything else is replay_mapped's: onto checked first, commit by commit, the same
  mapping, emptied-commit rule and Conflicted answer; it writes objects and moves no ref. replay_mapped keeps its
  ref-name tip, so its callers are unchanged. land's squash of part of a zone replays each commit alone with it
  (SPEC-land 12).
- **The continued mapped replay** (ADR 0079). land's resolve of a paused zone replay (SPEC-land 05) continues a
  replay_mapped that conflicted. It takes the resolved commit and replays the commits still to replay onto it. As
  built: `replay_mapped_continued_settling(git, onto, commit, resolved, replayed_tip, remaining, receipts) ->
  Result<Settled<MappedReplay>, JoinError>`. It goes commit by commit, as replay_mapped does, with the same
  emptied-commit rule, receipts and Conflicted answer. Its mapping holds this run only: the conflicted source
  commit maps to the resolved commit (to the running tip when the rule drops it as emptied), and the rest map as
  replay_mapped maps them. The caller keeps the earlier rounds' mapping. It reads no remembered resolutions. It
  writes objects and moves no ref.
  - **The resolved commit, from one rule.** join exports `resolved_commit_of(git, commit, replayed_tip,
    resolved_tree) -> Result<Oid, JoinError>`, the same rule a request's resolve uses (WO-join-3), taking plain fields
    in place of the paused state. It writes the resolved tree on the replayed tip with the conflicted commit's
    message (trailers and change ID kept) and author (its date unchanged), and it refuses an empty author date
    before writing (WO-join-1c). land calls it before the continued replay, so the rule lives in join alone. land
    builds the resolved tree itself with gitio tree_with_paths_answered, as WO-join-3 says, with its refusals.
- Before any replay or merge_tree, join checks the `--attr-source` commit exists (gitio rev_parse): git exits 0 with
  every attribute unspecified when it names no object, and a `merge=union` file would then conflict.
- **Receipts** (ADR 0057). The caller passes the config's `receipts` (SPEC-cli 01), as a matcher, to every merge: replay,
  replay_mapped and replay_mapped_by_id, resolve's continued replay, the partner merge, release_partners' replay
  onto the zone side Z (WO-join-9), and land's merges (SPEC-land 01, 03, 05, 12). A conflicted path a pattern matches takes the onto side's entry, or none where onto has none,
  before remembered resolutions are applied; a rename/rename names the source path and both targets, and each is
  settled so. The onto side is the zone tip in a join, origin in a squash and after-publish, the integration tip
  in a landing: where the work goes. In a replay chain each commit settles to the running tip (ADR 0064).
  Partner merges always take conflicted receipts from the original requesting zone tip, including when
  a preceding partner changed the same path cleanly.
  A merge whose conflicts all settle is clean; one with others left is Conflicted with those only. A conflict git
  names no path for never reaches join as Conflicted: gitio answers it as a GitError (SPEC-gitio, ADR 0152). So the
  partner merge, a replay step and every other merge join makes answer it as their Git failure: nothing moved, no
  paused state, never PartnersConflicted or a pause with no files.
  Each answer lists the settled paths (JSON `settled`, one line `settled <n> receipt paths to <onto>`). Paths that
  merge clean are not touched. No pattern, nothing settles: every merge is as before.
  - join takes a matcher (a predicate on paths), never raw patterns: the caller builds it from the config's list
    with snapshot's save_refuse matcher, which snapshot makes public, so the patterns keep one reading (SPEC-cli
    01) and join keeps depending on gitio and oplog alone. join exports the settle as one public step; land runs
    it after its own merge_tree (would_merge, the squash, the landing merge). absorb passes none: it is no merge
    onto a moved side (WO-join-10). resolve's continued replay gets the matcher from its caller each run, never
    from the saved join state.
  - As built (ADR 0064): join's merges take a `Receipts` matcher and answer `Settled<answer>`, the answer and the
    paths settled, each once, in the order first settled. The public step is `settle_receipts(git, onto, outcome,
    receipts)`: `outcome` a merge_tree outcome whose ours is the commit `onto`; every matched conflicted path takes
    onto's entry, or is removed where onto has none, in one tree build; with no matched path it makes no git call.
    A replayed commit settles to the running tip before any remembered resolution is read, with remembering on or
    off. A rename/rename lists the source and both targets, and each one matched settles. The forms cli calls for
    a request's own merges are join_settling, join_on_base_with_origin_settling, resolve_on_base_settling,
    release_partners_settling and make_partner_merge_settling (SPEC-cli 03 and 05).
  - When git refuses the settled tree, or answers it unreadably (onto holds a folder at a matched path), nothing in
    that merge settles: its paths stay conflicted, and remembered resolutions apply to them as to any path. A
    remembered resolution is a person's own earlier answer to that conflict.

## WO-join-2: join
- The caller holds lock `join-<zone>` and has run oplog recover. Request base == zone tip: one op moves `zone/<zone>` to the
  request tip (fast-forward only). Zone moved: replay the request onto the zone tip; clean: one op moves the request
  branch; join returns the old and new tips and the caller runs folders move_folder_with_receipts (join does not depend on
  folders); stop, saying the request was rebased onto the zone's tip and the next step is `ccwuji join` (no word
  on tests: ADR 0156).
  Conflicted: no ref moves; the conflict state written; the files listed; next step `ccwuji resolve`.
- Repeat-safe: a request already contained in the zone answers "joined" and moves nothing.
- **The replay range is the request's own commits** (ADR 0060). It starts at the later of the folder record's
  base and merge_base(zone tip, request tip): each is an ancestor of the request tip, and on a request's own line
  one is always an ancestor of the other. So commits below the record's base, the zone's own, are never replayed,
  even when after-publish has moved the zone onto a new origin and they are no longer the zone tip's ancestors
  (their work is in the zone already, or folded into its published squash). Commits the zone already holds above
  the base (after a fast-forward join, which leaves the base) are not replayed either. The caller passes the
  record's base to every join, a plain one too (join_on_base with no partners). A record's base that is not an
  ancestor of the request tip (a branch made by hand) falls back to merge_base alone, as before. resolve's
  continued replay keeps the range its join started. `replay_range_start_with_origin(git, zone_tip,
  origin_tip: Option, request_tip, base)` answers that start with the origin clip below, public for land's squash
  of one request (SPEC-land 13, ADR 0101); it is the one public form.
  The range never takes a commit the zone tip or the origin branch already holds: such a commit is left out of
  the replay, whatever the start (Orc #16237). Two limits: when the start and merge_base(request tip, origin
  branch) are not on one line (a request that merged both), the start stays as above and origin's commits may be
  replayed; and a partner join's arms do not read the origin branch (Orc #16303).
  This rule is the plain join's (join_on_base with no partners). A partner join's arms replay M..tip as WO-join-6
  says, M being the record's base: a partner merge Wuji made on the request's line, so already the later of the
  two, and a partner join never fast-forwards (every arm records a new base, WO-join-7). Those arms take no
  merge_base and no fallback.

## WO-join-3: resolve
- First run: write the conflicted tree's versions of the conflicted paths into the folder (gitio write_blob_paths,
  markers included). A conflicted path the conflicted tree lacks (rename/rename) is skipped and listed; so is
  a conflicted submodule (gitlink) path, listed with its next step: populate the submodule in the folder and check
  out the commit it should have there, then resolve again (an empty submodule folder is recorded as the request
  tip's commit). The next run takes it from the caller's tree like any other path.
- The paused state also holds `files_written` and `rebased_to`, so resolve tells a first run from a next and
  a repeat finishes once.
- Next run: refuse while any marker remains in those files; else take the folder's tree from the caller (cli runs
  snapshot and passes it; join does not depend on snapshot). The resolved tree is gitio
  tree_with_paths_answered(conflicted tree, caller's tree, conflicted paths): only the conflicted paths come from the
  folder, and a path absent there is deleted. A conflicted path that became a folder is
  tree_with_paths_answered's refusal: resolve refuses, naming the path, and commits nothing. Its Unreadable (an
  answer from git that gitio cannot use) is refused too: resolve refuses naming no path, with gitio's message as the
  reason, and commits nothing (ADR 0014). Use the resolved tree as the resolved commit and continue the replay from
  the paused state.
- **The conflict-marker rule, from one place** (ADR 0079). join exports `marked_lines`, `read_marked_files` and
  `write_conflicted_files` (a resolve's first-run writer, answering written, absent and gitlinks). Any caller that
  writes or checks markers uses these: land's zone resolve (SPEC-land 05) among them. A type or helper they use
  inside stays crate-private unless a public signature names it.
- **The resolved tree's refusal, from one place** (as built, ADR 0081). join exports `tree_refusal(error:
  TreeWithPathsAnswerError, files: &[PathBuf]) -> JoinRunError`, its rule for a failed build of the resolved tree
  over the conflicted `files`:
  - a folder (FolderInFrom, FolderInBase) is ConflictedPathIsFolder naming it;
  - an Overlap is ConflictedPathRefused naming the first of `files` that is either of its two paths (no path when
    neither is there);
  - NotAsStored and Unusable are ConflictedPathRefused naming their path;
  - Unreadable is ConflictedPathRefused naming no path, its message the reason;
  - Git passes through.
  Each refusal keeps its Display text as the reason. join's resolve and continued replay use it, and cli's zone
  resolve answers land's Tree error with it (SPEC-cli 03).
- While paused the folder stays at the request tip; the caller moves it only after the join completes.
  Edits outside the conflicted files are not part of the resolution.
- When a resolve completes the replay: before its final op, folder_tree = gitio tree_with_paths_answered(old request
  tip's tree, caller's tree, every path resolved in this join, all rounds; the paused state keeps them). Rebased
  carries `folder_tree: Option<Oid>` (None from a plain join) and the final op records it in its `values` under the name
  `folder_tree` (SPEC-oplog WO-oplog-1; WO-join-3e, after WO-oplog-12), for the
  caller's folder move and for its repeat after a kill.
  - folder_tree stands for the folder as the join left it, the old tip with the resolved files, and is the tree the
    caller's move starts from (SPEC-folders WO-folders-4, `index_tree`). It takes no path from the new tip. A path the
    replay changed with no conflict, one filled from the store (WO-join-5) among them, was never written to the
    folder, so folder_tree keeps the old tip's version there, as the folder does, and the move carries it to the new
    tip. Taken from the new tip, it would leave the folder's old file under an index at the new version, a local
    edit that the move keeps and a save would commit.

## WO-join-4: early overlap
- `overlap(git, &[OpenRequest{name, base, tip}]) -> Vec<OverlapPair>`: the caller (cli) lists the zone's open
  requests from the folder records and passes each one's tip, or its last snapshot when it has one. For each,
  changed_files(base, tip); every pair sharing a path, with the paths. Read only.

## WO-join-5: remembered resolutions and merge rules by path
- On resolve, record per path: key = (base, ours, theirs blob ids), value = resolved blob, in
  `<common>/wuji/resolutions/`. In replay, a conflicted path whose key is known gets its remembered blob.
  - A key needs all three blob ids. A path missing on a side (added on both, or deleted on one) has no key, so it is
    neither recorded nor filled and stays conflicted. A resolution that deletes the path records nothing. A key whose
    remembered blob the repository no longer holds is read as unknown, never as an error.
  - A conflicted path that is not unicode is never filled and stays conflicted. The tree paths Wuji writes are text
    (GitObjects' tree_with_blobs takes `String` paths, and gitio fails such a path, SPEC-gitio). This is decided from
    the path itself, before git is asked anything about it, so a zut proves it on git-memory with a path that is not
    unicode (a Unix test makes one), and tree_with_blobs is not called for it.
  - The store is read only by a request's own replay in join: replay (WO-join-1) as join, join_on_base,
    join_on_base_with and release_partners run it, and resolve's continued replay (WO-join-3). absorb's rewrite reads
    none, since its new tip must be T's tree with only the folded hunks (WO-join-10, "The check"), so its conflicts
    leave hunks as that WO says. Nor do replay_mapped, replay_mapped_by_id and the continued mapped replay: their
    callers are land's after-publish zone move, its resolve of a paused zone replay and its squash of part of a zone,
    and land applies no remembered resolutions (SPEC-land 01). A zone replay's resolve records none (ADR 0079).
  - When a resolve records. A resolve records its round's resolutions after its continued replay, once the round
    is accepted: paused again, just before it writes the new pause; clean, once its folder tree is built and before
    its final op. So the round's own continued replay does not read them; they fill from the next round or the next
    join on. A resolve refused before that point (a marker left, a path that became a folder, a tree it cannot
    build) records nothing. A refusal after it leaves them. A clean resolve saves the state with its new tip before
    its final op, so a repeat goes by what was saved: after a refused new pause, or a refused save of that state,
    the repeat continues the replay again and records the same entries again; after a refused final op it finishes
    from the saved state (WO-join-3) and writes no entry.
  - What a join's resolves record, and the op that names it (ADR 0077, ADR 0078). A paused join writes no op, so
    the one op of a conflicted join is its last resolve's final op, and it names what every round of the join wrote.
    - Each round, once accepted and before it writes the store, reads each key it will write and saves the pairs in
      the state it resolves from, as wuji-join.json's `resolutions`. A key the list does not name yet takes the blob
      the key holds, or `none`, as its `<before>`; a key it names keeps its first `<before>`. Either way the blob
      this round writes is its `<after>`. Then it writes the store. A new pause carries the list on, and a clean
      resolve's saved state (with its new tip) holds it. The list is an array of strings `<key> <before> <after>`,
      written only when it has an entry, so older states read unchanged.
    - The final op carries one value pair per entry, after the values WO-join-7 lists, in the list's order: name
      `resolution <key>`, the key as the store names it, value `<before> <after>`, `<before>` being a blob or
      `none`. A repeat after a refused final op takes them from the saved state. The state that op records under
      `join_state` holds no `resolutions`: undo puts every pair back, so the paused join it restores starts with none.
      Undo's restore of that paused join (restore_join_state) overwrites a state file holding the undone resolve's
      own finished state, whatever resolutions it holds: it is the same join. A file holding another paused join is
      kept (StatePresent).
    - A repeat or a kill after the save goes by the saved list, so a key written again keeps the `<before>` it had
      before the first write, and no refusal or kill leaves an entry that no record names.
    - join gives undo one public call, `put_back_resolutions(git, op: &ValuedRecord) -> Result<ResolutionsPutBack
      {put_back, kept}, JoinRunError>` (as built). It takes the resolve's final op, reads its values and puts the
      store back. A `resolution` value that does not decode is RecordedStateCorrupt, refused before any write. Each key
      that still
      holds its `<after>` is set to its `<before>`, or removed when that is `none`; a key holding its `<before>` is
      back already; a key holding anything else was written since and is left, and named in the answer. A second
      call finds every key already back and changes nothing. A record with no such values (a resolve before this
      change, or a join whose resolves recorded nothing) puts nothing back.
    - RecordedStateCorrupt is one refusal for any value an op recorded that cannot be read back as that op's: one
      that does not decode, the paused join's state that restore_join_state reads or a `resolution` value that
      put_back_resolutions reads; or a recorded state that decodes but does not fit its op (as built,
      recorded_join_state): `rebased_to` or `folder_tree` set, `resolutions` present, `request_ref` not the op's
      moved ref, or the op's old value for that ref not the state's `request_tip`. So its own words name neither a
      cause nor a next step, and `<reason>` says which it was: `the values op <op_id> recorded cannot be read back:
      <reason>; nothing was written`. The caller gives the next (SPEC-cli 04).
    - `check_restore_join_state(git, folder, op)` (as built), which cli runs before undo's snapshot and op, gives
      the refusals restore_join_state and put_back_resolutions would give from the record and the state file. It
      writes nothing and reads no ref. It decodes every `resolution` value with the recorded state, so an
      undecodable one is RecordedStateCorrupt before anything moves. restore_join_state itself decodes no
      `resolution` value: the state it restores holds none (above).
- `merge=union` honoured through `--attr-source`, wherever git reads it (WO-join-1): onto's `.gitattributes` or the
  repository's `info/attributes`.
- **Lock files are regenerated, not merged** (ADR 0080). A path whose `merge` attribute is `wuji-regenerate` (or
  `mortar-regenerate`, its spelling before the rename; ADR 0027), read from onto as every merge reads it, takes
  the side merged onto wherever both sides changed it. Wuji runs no build.
  - How: join runs these merges with a git merge driver of each name that keeps the current side: `-c
    merge.wuji-regenerate.driver=true -c merge.mortar-regenerate.driver=true`, given per run and never written to a
    config file. The current side is the side merged onto: the running tip in a replay, the merge so far in a
    partner merge. git runs a driver only where both sides changed the path. So a lock file changed on one side
    takes that side, as any path does, and a lock file never conflicts or gets markers. Native replay honours the
    driver as merge-tree does (git 2.56, checked).
  - Where: a request's own merges in join only. That is replay as join, join_on_base, join_on_base_with and
    release_partners run it (native and fallback), resolve's continued replay, and make_partner_merge. absorb's
    rewrite is not one of them: its tree must be T's with only the folded hunks (WO-join-10). Nor are replay_mapped,
    replay_mapped_by_id or the continued mapped replay, whose callers are land's.
  - land's merges keep git's text merge. Without the config, git reads a driver name it has no definition for as
    its text merge, so land needs no change, and a published squash never carries origin's lock under a zone's
    manifests.
  - The list. Each of those merges answers, beside its answer, the paths it kept so: each path both sides changed
    whose `merge` attribute, read from onto, is one of the two names (gitio merge_attr, SPEC-gitio). A pause
    carries the list so far in the paused state, and the clean answer gives the whole list. The list rides beside the
    answer as `settled` does, through twins so cli and land keep building. Its names are the join lane's.

## WO-join-6: a request on its partners' merge
- `make_partner_merge_settling(git, zone_tip, partners, receipts) -> Settled<PartnerMerge>`, PartnerMerge being
  `Merged(RequestBase{base, partners}) | Conflicted{zone, files}` (as built; ADR 0066): the zone tip merged with
  each partner tip in turn (merge_tree with `--attr-source`, rules by path as in replay), then commit_tree with
  parents the zone tip and the partners as given. Partners already in the zone are dropped; with none left the base
  is the zone tip. Deterministic: the zone tip's author is M's author and committer, with its date, so a repeat
  makes the same M. Each merge's conflicted receipts come from the requesting zone tip (WO-join-1 "Receipts").
  Gitio applies configured table unions before returning unresolved paths. A merge with paths left is Conflicted,
  naming the partner zone and files, and makes nothing. Used by the cut (`ccwuji folder request --with`) and
  `folder refresh --with`, which pass the config's receipts (SPEC-cli 05), and by join_on_base's moved case. Its
  plain form is gone (as built), as the plain joins below are; this spec still calls the merge
  make_partner_merge where it says what the merge does.
- join_on_base, the join of a request made on a base, answers `Plain(JoinAnswer) | ZoneJoined{..} | Rebased{..,
  base} | PartnersConflicted{zone, files} | PartnerFirst{partners}` (PartnerFirst: "Unchanged inputs" below, ADR
  0157). Its public form is join_on_base_with_origin_settling with no names (below).
  Each `_settling` form is the one form of its entry point (ADR 0066, "Twins, then one form"; as built): the
  plain join_on_base, join_on_base_with, release_partners and make_partner_merge are gone, and resolve_on_base is
  join's own, inside resolve_on_base_settling. This spec still calls each join by its plain name where it says what
  the join does. No partners: today's join, as Plain. Zone and partners where
  M had them: M..tip replayed onto the zone tip, one op moving the zone and the request ref, no stop; a replay
  conflict on a file a recorded partner changes is PartnerFirst, nothing moved ("Unchanged inputs" below). Moved:
  M' made as above, M..tip replayed onto it, the request ref moved, the new base returned for the caller's record,
  stop. A conflict making M' is PartnersConflicted: a refusal, nothing moved, no paused state. A missing
  partner ref is JoinRunError::ZoneMissing.
- **Nothing to join** (ADR 0151). Before any merge or replay, every form of join_on_base (no partners included)
  compares the request tip's tree with its base's tree: M's for a request on partners, else the zone commit its
  record names. Equal while M..tip holds at least one commit is `NothingToJoin { base: RequestBase }`, a
  BaseJoinAnswer beside PartnersConflicted. It is a refusal, an answer and not a JoinRunError variant: nothing
  moved, no op written, no paused state, and no ref deleted, the snapshot refs included. A request with no commits
  since its base answers as before. This keeps a join from moving a request ref onto a tree that holds none of its
  own work.
  - **Already joined comes first.** A request whose tip the zone already holds (the tip is the zone tip or one of
    its ancestors) is joined already: its work is on the zone. That answer stands as built. zone_request_op moves
    only the request when the replay tip is the zone tip (zone_request_op.rs:26), it is exit 0, and the answer says
    the request is already on the zone. The check above runs only for a request whose tip the zone does not hold.
    So NothingToJoin means one case only: commits that the zone does not have but that change nothing beyond the
    base, such as a partner's changes replayed with none of the request's own.
- A replay conflict pauses as WO-join-3. The paused state (wuji-join.json) gains optional `base` and `partners`
  keys, absent for a plain join, so resolve hands the caller the request's new base.
  `resolve_on_base_settling(git, folder, tree, actor, receipts) -> Settled<(JoinAnswer, Option<ResolvedBase>)>` (as
  built) returns it with Rebased. `ResolvedBase {base: RequestBase, left_partners: Vec<LeftPartner>}` and
  `LeftPartner {zone: String, files: Vec<PathBuf>}`, both exported from join: `base` is the request's new base and
  `left_partners` the partners the resolve left, each with its files (empty when none were left; the cases below).
- **A resolve keeps the partners** (ADR 0135). A set member's resolve that completes never leaves the request without
  the partners its paused state records. Which case a pause is comes from its state:
  - the moved case: the state's `base` names partners ({M', partners}; `base` and `partners` in wuji-join.json);
  - the unchanged case: the state's `base` is {onto, []} and its `base_before` names partners (`base_before` and
    `partners_before`, WO-join-7). Those are the recorded partners, each at the tip recorded there;
  - a plain request: neither names partners, and resolve makes no merge.

  A moved-case remerge whose partners were all dropped pauses as the unchanged case does. Its resolve then drops
  them again, as below, and ends on {onto, []}.
  - **The unchanged case.** Its pause replays onto `onto`, the zone tip it read, without the partners, so its
    resolve ends with the request's commits on `onto`. resolve then makes the partner merge again: make_partner_merge
    over `onto` and the recorded partners, each at its recorded side. The paused state holds no zone name, and a
    zone that moved since the pause is a changed input for the next join. The request's resolved work is put on
    that merge, and the base after is {that merge, those partners}. The resolution is kept, and resolve asks for it
    no more.
  - **The moved case.** Its pause already holds {M', partners}, and resolve answers that base, as before.
  - **Unchanged inputs.** The next join with the same zone tip and the same partner sides is the unchanged case. It
    joins without the conflict coming back, since nothing it replays meets it again: the resolution stays the
    request's, and resolve never asks for it again on unchanged inputs (ADR 0135).
    - **Partner first** (ADR 0157). The one case that cannot join is the request whose own commits edit a file a
      partner also changes: the join replays them onto the zone tip without the partner, and that replay conflicts
      whatever anyone resolves, until the partner joins. So when the unchanged case's replay of M..tip onto the zone
      tip conflicts and a conflicted file is one a recorded partner changes, the join refuses before anything
      moves: `PartnerFirst {partners: Vec<PartnerFiles>}`, `PartnerFiles {zone, request: Option<String>, files}`,
      each partner that changes a conflicted file, in the record's order, with those files. A file a partner
      changes is one whose content differs between the zone tip M was made on (M's first parent) and that
      partner's recorded side. It is a refusal, an answer and not a JoinRunError variant: nothing moved, no op
      written, no paused state, the request ref and its resolution untouched. The cli's next is to join after the
      partner has joined the zone (SPEC-cli 03); that join is then a moved case (the zone moved) and remerges.
    - It is no ban on overlap. A request that shares files with its partner joins as before whenever the replay
      is clean, and a replay conflict whose files no partner changes pauses as WO-join-3, as before.
  - **Changed inputs.** A zone or partner side that moved is a moved partner: a remerge on the new inputs, never a
    reuse of the merge resolve made.
  - **A partner the zone already holds** is dropped, as make_partner_merge drops one. With none left the base after
    is {onto, no partners}, and the folder holds no partner files.
  - **The merge conflicting.** When make_partner_merge conflicts over `onto`, the resolve still stands, and the
    request stays on `onto` with base {onto, no partners}. The answer carries the conflict's partner zone and files
    beside the Rebased, so the cli can say that the partners were left and why. The next join naming those partners
    remerges. While that merge still conflicts it answers PartnersConflicted (exit 3, nothing moved), so the request
    never loops through resolve. Once the zone or a partner has moved so that it merges clean, the join goes on onto
    the new merge, and a replay conflict there pauses as the moved case does (cli #23056).
  - **The resolved work conflicting on the merge.** When the merge is made but the request's resolved work does not
    replay cleanly onto it, the resolve still stands as the merge conflict does: no new pause, the request stays on
    `onto` with base {onto, no partners}, and the answer carries the partners left beside the Rebased. The replay
    meets the merge of all of them, not one partner, so each partner the merge kept is listed with the replay's
    conflicted files; a partner the zone already holds was dropped, not left, and is not listed. The next join
    naming those partners remerges, and a replay conflict there pauses as the moved case does. That pause's resolve
    answers {M', partners}, so the request does not loop through resolve; own commits that edit a partner's file
    are answered PartnerFirst at the next join, as under Unchanged inputs.
  - Tests: ZIT (join zone) for each case above. After a resolve in the unchanged case the record names the
    partners. The next join with the same partners is then ZoneJoined with no conflict, and like any ZoneJoined it
    rewrites the record to {the zone's tip before the join, no partners} (SPEC-cli 03). A partner side moved after
    the resolve remerges onto the new side. Partner first (ADR 0157), reproduced first: a member whose own commit
    edits a file its partner changes, resolved once in the unchanged case, then joined again with the same inputs,
    answers PartnerFirst naming the partner and the file, with the zone, the request ref and the folder unmoved and
    no paused state; a second join answers the same, never a pause; once the partner has joined the zone, the join
    remerges and goes on. A member sharing a file with its partner whose replay is clean joins as before.
- **A partner is a zone, or one open request of a zone** (ADR 0047). Partner, and RequestBase's partners, carry an
  optional request: `Partner {zone, request: Option<String>, tip}`, the tip being the side merged.
  make_partner_merge merges the sides it is given, as before, and keeps each partner's `request` in the base it
  answers. A request partner's side is the tip of `refs/heads/req/<zone>/<request>`, never its snapshot ref, read
  once per call. It is read as its zone's tip (`refs/heads/zone/<zone>`) instead, with why, when:
  - `joined or gone`: the branch does not exist, or during join the zone already holds its tip;
  - `holds this request's own work`: among the commits the side holds and this zone's tip does not, one carries
    this request's Wuji-Request and Wuji-Zone trailers. Merged in, those commits would sit under the request, and
    the replay of its own commits would drop them as already present, so they would never reach the zone.
  - `holds a commit whose trailers cannot be read`: among those commits, none carries this request's trailers, but
    one has a malformed Change-Id. oplog's reader then refuses the whole message (WO-oplog-4), so join cannot tell
    whether that commit is this request's own work. The side is taken as its zone's tip, never guessed at, so the
    rule above cannot miss own work. The partner's other unjoined work waits until that commit is mended. Like the
    rule above, it applies only to a join, never to the cut.

  At a cut, an existing named branch always supplies its tip. Only a missing branch falls back to the zone.
  A cut with `<zone>@<commit>` takes the resolved commit after the reachability check in SPEC-cli 05.
  join_on_base reads every partner's side by the join rules above. A zone
  partner's side is its zone's tip, as before. A side that is not the tip recorded for that partner is a moved
  partner. A missing partner zone ref is still JoinRunError::ZoneMissing. Each request partner read as its zone's tip
  is answered beside the answer, as `as_zone` [{zone, request, why}], so the cli can say so. The paused state and the
  op values (WO-join-7) keep each partner's `request`.
- **`join_on_base_with_origin_settling(git, folder, zone, request_ref, &RequestBase, origin, names, actor,
  receipts) -> Settled<BaseJoinWith>`** (ADR 0047, ADR 0066; as built), beside join_on_base. `origin` is the replay
  clip, the tip of the local `origin_branch` (SPEC-cli 03 item 2); it is the one form, with no wrapper that passes
  no origin. `names` are the partners this join merges with, each `{zone, request: Option}`; the
  harness passes them, so a member can read a partner's request that opened after its own cut. Empty `names` mean
  the record's own partners, in the record's order, each read as a named one is, so join_on_base_with with none is
  join_on_base. An empty list never asks for a join without them: each is kept or dropped by the rules below, as a
  named one is. The harness takes a request off its partners with release_partners_settling (WO-join-9).
  - Each side is read by the rule above. A partner whose side the zone already holds is dropped, as
    make_partner_merge drops one.
  - The rest are compared with the record's partners by name and side, in any order (ADR 0138). The same partners at
    the same sides, with the zone unmoved, is the unchanged case (ZoneJoined), whatever order the caller named
    them in. The order is not an input to the merge's content: the inputs are the zone tip and each partner's side
    (ADR 0135).
  - Anything else is a moved partner: a remerge onto the zone tip and those sides, then Rebased with the new base,
    and a stop. The remerge takes the partners the record already holds in the record's order, then the new ones
    in the order the caller named them. So the record's partners keep their places however a caller lists them,
    and one new partner always comes last. Two or more new partners follow in the caller's order, so naming them
    in another order gives another parent order. A record with no partners is no exception, so a plain request can
    be put on its partners' merge at its join, its partners in the caller's order.
  - Its answers, refusals, ops and pauses are join_on_base's. join_on_base is join_on_base_with over the record's
    own partners, as before.
- **The exports for cli** (ADR 0047), in the squash that adds Partner's `request`:
  - `PartnerName {zone, request: Option<String>}`, the type of `names`.
  - `partner_side(git, partner: &PartnerName, joining: Option<&Joining>) -> Result<PartnerSide, JoinRunError>`
    reads one side by the rule above. `Joining {zone, request, zone_tip}` is the request whose own work the side
    must not hold; None is the cut, where only `joined or gone` applies. `PartnerSide {tip, as_zone:
    Option<String>}`: here `as_zone` is the why alone, one string, Some when the side is the zone's tip in place of
    the request's. It is not BaseJoinWith's `as_zone` below, a list of AsZone {zone, request, why}, one for each
    partner so read; both keep their names as built. status's `partner_moved` calls it.
  - `cut_partner_side(git, name: &PartnerName, pin: Option<&str>) -> Result<Option<PartnerSide>, JoinRunError>`
    reads one `--with` side for the cut (SPEC-cli 05 "Cutting a request with partners"). With no pin it is the
    rule above for the cut: the request's branch tip, or the zone's tip with `as_zone` `joined or gone` when that
    branch is missing; a missing zone branch is `ZoneMissing`. A pin is a full 40- or 64-hex id in lowercase, the
    form Oid::parse takes: cli expands an abbreviation before it calls join (SPEC-cli 05), since rev_parse through
    the git traits takes only full forms (SPEC-api git-memory "rev_parse"), and gitio's rev_parse answers
    lowercase. Any other form, uppercase hex included, is `None` without asking git. With a pin, the pin is resolved once, and `Some`
    of that commit (`as_zone` None) only when it is reachable from the zone branch or a request branch of that
    zone; an unknown or unrelated pin is `None`, and a moving tip is never put in its place.
  - join_on_base_with answers `BaseJoinWith {answer: BaseJoinAnswer, as_zone: Vec<AsZone {zone, request, why}>}`,
    inside the settling form's `Settled`.
    join_on_base and make_partner_merge keep their answers; make_partner_merge reads no side, so the cut takes
    as_zone from cut_partner_side. cli calls join_on_base_with_origin_settling whenever the record has partners or `--with` is
    given, with the record's names when there is no `--with`.

## WO-join-7: ops record the request base
The cli rewrites the folder record's `base` (the join boundary) after a join or resolve that replays the
request, and must finish or undo that rewrite after a kill (SPEC-cli 03). So join records the base in its ops.
- **What records it.** join_on_base's join-rebase op and its join-zone-request op record the request base before and
  after, in the op's values (SPEC-oplog `values`). So does resolve's final op, for a pause that came from
  join_on_base.
  - The keys are `base_before`, then `base_after`, after the op's existing values.
  - Each value is `{"base":<hex>,"partners":[{"zone":<name>,"tip":<hex>}...]}`. A request partner (WO-join-6)
    writes `"request":<name>` between `zone` and `tip`; a zone partner writes none, so earlier values read unchanged.
  - Before is the RequestBase passed to join_on_base. After is:
    - for a plain Rebased or a ZoneJoined: the zone tip replayed onto, with no partners;
    - after a remerge: the new merge and its partners;
    - for resolve's final op, the base the resolve answers (below): the paused state's base (the moved case); for
      a set member's unchanged case, the partner merge resolve made over `onto` and the partners from the state's
      `base_before`, or `{onto, []}` when that merge conflicts, the resolved work conflicts on it, or no partner is
      left (WO-join-6 "A resolve keeps the partners"); otherwise `{onto, []}`.
  - Resolve's final op values are `[folder_tree, join_state, base_before, base_after]`, then its `resolution <key>`
    values (WO-join-5).
  - Nothing records base values in three cases, and all three keep their log byte-identical:
    - a fast-forward, which leaves `base` unchanged;
    - plain `join::join`, which knows no base;
    - a state paused before this change.
- **`recorded_base(op) -> Recorded{before, after} | NotRecorded | Unreadable{reason}`** is the one public reader. It
  takes the op only: the caller picks the record (for example the newest done join op on the request ref).
  - NotRecorded: another kind, or an op lacking either value (ops older than this). NotRecorded is never an error.
  - Unreadable: a value that does not decode. Its reason starts with the key.
  - Any phase is read. An undo leaves the undone op's values in the log, so `before` stays readable.
- **`resolve_on_base_settling` answers the base after beside every Rebased,** the same base its final op records as
  `base_after` (above):
  - the state's base, in the moved case;
  - in a set member's unchanged case (`base` without partners, `base_before` with them), {the partner merge
    resolve made over `onto`, the partners from `base_before`}. It is {onto, []} when no partner is left, the merge
    conflicts, or the resolved work conflicts on it. A conflict's partners and files are carried beside the
    Rebased (WO-join-6);
  - `{onto tip, []}` for a plain pause.

  Before this change a plain Rebased answered None. Every other answer is still None.
- **`wuji-join.json` may carry `base_before` and `partners_before`,** after `base`/`partners`. They are written
  only when set, so older states read unchanged.
- **The join-zone-request op keeps the zone ref Protected**, and goes through oplog's
  `apply_protected_with_values` (SPEC-oplog WO-oplog-1; WO-join-zone-move-protected). For a
  zone moved after join read it:
  - Sideways, or forward past the tip read: Protected. Nothing is written to the log and nothing moves.
  - Back to an ancestor of the tip read (an outside rewind): oplog's forward check passes it, and the transaction
    fails on the stale old value. The answer is OpFailed, with intent and failed records written and nothing moved,
    as before. oplog's check is unchanged.
  - When the op has no zone move (`to` is the zone tip), there is nothing to protect.

## WO-join-9: a request released from its partners (ADR 0047)
When a set ends, or drops a zone, the harness takes each open request of that zone off its partners, so its next
join is a plain one and carries no partner's work onto the zone.
- `release_partners_settling(git, zone, request_ref, &RequestBase, actor, receipts) -> Settled<Released{from, to,
  base} | NotOnPartners | Conflicted{files}>` (as built; ADR 0066). The caller holds `join-<zone>`, has run
  recover, has finished any pending folder move, and has saved the folder's work, so every edit is in a commit.
  - No partners: NotOnPartners, nothing read or moved.
  - Otherwise the zone side is Z, the base's first parent: the zone commit its merge was made on
    (make_partner_merge's first parent). The request's own commits (base..request tip) are replayed onto Z, as
    WO-join-1 replays (merge attributes from Z, empty commits by WO-join-8's rule).
  - Clean: one op moves the request ref from its tip to the replayed tip. Its kind is `join-rebase`, since it is a
    rebase of the request, and its reason names the release. It records `base_before` (the base passed) and
    `base_after` ({Z, no partners}) as WO-join-7 says. So a kill before the folder move, and an undo, are finished
    and reversed as a plain join rebase's are (SPEC-cli 03 item 3, SPEC-cli 04), and recorded_base reads it. The
    answer is Released, with the old tip, the new tip and the new base {Z, []}. A request with no commits of its own
    moves to Z.
  - Conflicted: the replay's conflicted files. No ref moves, no paused state is written, and nothing is logged. The
    request keeps its partners, and its next join goes as any set member's does (WO-join-6): its own commits reach
    the zone without the partners' content, and a conflict there pauses for resolve.
  - The zone does not move, and Z is used even when the zone has moved since: the request's next join meets the
    zone's newer commits as any request does.

## WO-join-10: absorb, a fix folded into the commit that last touched its lines (ADR 0049)
`absorb(git, zone, request_ref, base: &Oid, tree: &Oid, paths: &[String], actor) -> Result<AbsorbAnswer,
JoinRunError>`. The caller holds `join-<zone>`, has run recover and has finished any pending folder move. `base` is
the folder record's base, `tree` the snapshot's tree, and `paths` the changed paths save's rule lets through
(SPEC-cli 02); join folds within them and reads no folder.
- **The own commits.** T is the request ref's tip. The own commits are gitio first_parent_list(base, T): T's
  first-parent line back to base, oldest first, the line the line origins below are read along. Those the zone's
  tip (`refs/heads/zone/<zone>`) holds are not rewritten, since a join already gave them to the zone; the rest, R,
  may take a fold. One of R with more than one parent: OwnMerge {commit}, nothing read further.
- **Which paths.** Each of `paths` whose entries differ between T's tree and `tree`. The caller's paths come from
  gitio changed_files, which lists only entries that differ and never a folder, so a path the same on both sides
  does not arrive; join may still skip a file whose blob ids match. Each side's kind is read with gitio
  tree_entry_kind. A path is left whole, with why, when it is not a file or an executable file of the same kind on
  both sides: `a new file`, `a deleted file`, `a changed file kind` (a link or a nested repository on either side
  among them). So is one either side of which holds a NUL byte in its first 8000 bytes, as git tells binary: `not
  a text file`.
- **The line diff.** `wuji_types::line_diff`, pure; join keeps no copy of its own. Lines end at `\n`
  (`wuji_types::split_lines`), the last may lack one, and the hunks (`wuji_types::LineHunk`) are a shortest edit
  script's runs of changed lines (Myers, as git's default diff). Blobs are read with gitio object_bytes, as stored.
- **Line origins.** Each line of T's version of a path has the own commit that last made it, or none. They are
  computed oldest first along the first-parent line from base to T: a path's version at base gives every line none;
  each commit's version, diffed against its parent's, gives its inserted lines that commit and keeps the rest. A
  missing version is an empty file.
- **Each hunk's home.** The hunks are the line diff of T's version against `tree`'s.
  - A hunk that replaces or deletes lines goes to C when every such line's origin is C and C is in R.
  - A pure insertion goes to C when the lines on both sides of it in T (those that exist) have origin C in R.
  - Any other hunk is left, with the first why that holds, in this order: `no commit of this request touched these
    lines` (an origin none, or no line on either side), `the commit that last touched these lines is already in the
    zone`, `more than one commit of this request last touched these lines`.
- **Nothing to fold:** no hunk has a home. NothingToFold {left}; nothing written.
- **The rewrite, in the store.** The commits of R older than the oldest home stay as they are. From it on, each
  commit is replayed onto the rewritten one before it, as WO-join-1's fallback replays (merge attributes from T). A
  home is then given its hunks: a three-way merge (merge_tree, `--merge-base` T) of the replayed commit with X, where
  X is T's tree with each path's version that has those hunks applied (gitio tree_with_blobs). With `--merge-base`
  git takes trees for both sides. Messages, authors and trailers are kept, the change ID among them. No ref moves
  and no hook runs.
  - **A conflict leaves hunks, never the whole fix.** git's merge conflicts on changes to adjacent lines, so a fix
    beside a later commit's change cannot go into an earlier one. A fold into C that conflicts leaves C's hunks in
    the conflicted files. A replay of a later commit D that conflicts leaves, of the homes before D, every hunk in
    D's conflicted files. The why is `folding into <commit> conflicts with a later commit of this request`. When the
    conflicted files hold none of those hunks, the fold's conflict leaves every hunk of the home being folded, and
    the replay's every hunk of the nearest home before D. The rewrite is then made again without them. Each round
    leaves at least one hunk, so it ends, at worst in NothingToFold.
  - **A home that replays empty** (its change already made below it) leaves its hunks, why `the commit that last
    touched these lines would be emptied`, and the rewrite is made again. A commit with no hunks that replays empty
    is dropped by WO-join-1's rule; the check below still holds.
  - **The check.** The new tip's tree must equal T's tree with every folded hunk applied (tree_with_blobs).
    Otherwise Mismatch {paths}, a refusal; nothing moved.
- **The op.** One op of kind `absorb`, through oplog's apply, moves the request ref from T to the new tip, key
  `absorb:<request ref>:<T>:<new tip>`, actor the caller's. A ref moved since T: JoinRunError::OpFailed, nothing
  moved. The op records no `base_before` or `base_after`, since the base does not move; recorded_base answers
  NotRecorded for it, as for every kind but join's two (WO-join-7).
- **The answer.** `AbsorbAnswer::{Absorbed | NothingToFold {left} | OwnMerge {commit} | Mismatch {paths}}`; the two
  refusals are answers, not JoinRunError variants, since cli matches JoinRunError exhaustively. JoinRunError keeps
  its variants. `Absorbed {from, to, folded: Vec<Fold>, left: Vec<Left>}`. `Fold {path, start, count, commit,
  into}` names a hunk by the folder's lines, as a unified diff's new side names them (count 0: lines deleted after
  line `start`), the own commit it went to and that commit's rewritten id. `Left {path, start: Option, count:
  Option, why}`, with no lines for a path left whole. NothingToFold carries the same `left`.
- The folder is the caller's: its files already hold every hunk, so only its index moves, to the new tip (SPEC-cli
  02). join does not depend on folders.

## Tests
ZUT: commit selection, overlap computation, resolution keying, the stop-after-rebase and paused-state decisions as data.
RIT (Nagatha): fast-forward join; a zone moved under a request rebases and stops; a conflict lists files,
writes markers, resolves and joins; `merge=union` merges clean; a kill mid-join recovers and a repeat finishes once.
ZUT (ADR 0047): the partner side's whys in their order as data, a side holding a commit whose trailers cannot be read
among them.
ZIT (join zone, ADR 0047): a request partner's side is its branch tip; it is read as its zone's tip when its branch is
gone, when the zone holds its tip, and when it holds the joining request's own commits, whose join then keeps every
one of them; join_on_base_with with empty names joins as join_on_base over the record's partners, unchanged and with
one moved; release_partners onto Z, with and without commits of its own, and a conflicted release that moves nothing.
ZIT (join zone, ADR 0138): a request on four partners joined with the same names in a different order is ZoneJoined,
nothing moved; with one side moved and the names reordered, the remerge's parents are the zone tip and then the
partners in the record's order.
ZUT (ADR 0049): the line origins as data (the line diff's own ZUTs are in wuji-types; SPEC-api); each hunk's home (one commit, an insertion between two
lines of one commit, a line from before the base, a line of a commit the zone holds, lines of two commits); the
check's Mismatch as data, since only a fault reaches it (no ZIT).
ZIT (join zone, ADR 0049): a request of three commits takes a fix to the first commit's lines and a fix to the
third's, every commit keeps its change ID, and the new tip's tree is the old one plus both fixes; a new line beside
no one commit's lines is left; an executable file keeps its kind; a fix beside a later commit's change is left and
the rest still folds; a request whose commits the zone holds folds nothing into them.
No test (ADR 0049): three guards of the rewrite that no repository a test can build reaches, because a hunk is homed
by its lines' origin. A later home that replays empty would need earlier folds to make its whole change, but a fold
changes only lines of an earlier home. The two fallbacks for a conflict in none of the hunks' files would need git
to conflict outside the folded paths, but a fold and the replay after it change only those paths. Each guard still
leaves at least one hunk, so the rewrite ends. Like the check's Mismatch, each is owed no ZIT.
ZIT (join zone, ADR 0052): a join run in a linked folder replays a request onto a moved zone; both have added lines to
one file, no commit holds a `.gitattributes`, and `merge=union` for that file is written only in the repository's
`info/attributes`. The join rebases the request clean (Rebased) and the file keeps both sides' lines. Without that
line, the same join answers Conflicted on the file.
ZIT (join zone, WO-join-5): a path resolved once is filled with its remembered blob when a later replay of a request
meets the same three blobs, and that join answers clean; a path added on both sides, and one whose resolution deleted
it, stay conflicted on the repeat; absorb's rewrite and replay_mapped fill nothing from the store; a replay that fills
one path and pauses on another, once resolved, leaves a folder moved from folder_tree to the new tip (gitio
folder_move_with_receipts) holding the remembered blob, with nothing left to save there. ADR 0077: a resolve's op carries
`resolution <key>` values for the keys it wrote, and join's put-back call on them leaves the store as before that
resolve, so the next replay of the same conflict stays conflicted; a key a later resolve rewrote is left and named;
a second call changes nothing. ADR 0078: a join paused twice, each round resolved, ends with a final op naming both
rounds' keys, and the put-back leaves the store as before the join; the repeat after a refused final op carries the
same values; the op's `join_state` holds no `resolutions`.
ZIT (join zone, ADR 0080): a request and the zone both change a lock file marked `merge=wuji-regenerate` in
`.gitattributes`; the join rebases clean, the lock file is the zone's, and the answer lists it; a lock file changed on
the request's side only keeps the request's version and is not listed; a partner merge keeps the merge so far's
version and lists it; `merge=mortar-regenerate` does the same. A RIT (Nagatha): land's squash of such a zone
against origin keeps git's text merge.
