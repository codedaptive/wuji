# SPEC api: wuji-types, wuji-api and their implementations (ADR 0107 wave 1, ADR 0120 wave 2, ADR 0122 wave 3, ADR 0132 wave 4, ADR 0142 wave 5)

These crates are the bottom of the layers in SPEC-layers.
- `wuji-types` holds the data every crate passes around.
- `wuji-api` holds the traits the logic crates reach git (wave 1), the op log's store (wave 2), the op log itself,
  the file system and processes (wave 3), join and snapshot (wave 4), and folders and land (wave 5) through.
- `join-memory` and `snapshot-memory` are join's and snapshot's stand-ins, for land's tests (wave 4); join's
  `Join` and snapshot's `Snapshot` are the real ones.
- `folders-memory` and `land-memory` are folders' and land's stand-ins, for verbs' tests (wave 5); folders'
  `Folders` and land's `Land` are the real ones.
- `git-memory` is the git traits' stand-in.
- `oplog-files` is the op log store's real implementation, and `oplog-memory` its stand-in (wave 2). From wave 3
  oplog-memory also holds the op log's stand-in, `LogMemory`, and oplog's `Log` is the op log's real one.
- `wuji-system` is the file system's and the process runner's real implementation, and `system-memory` their
  stand-in (wave 3).

wuji-types, wuji-api and git-memory belong to the gitio zone; oplog-files and oplog-memory to the oplog zone;
wuji-system and system-memory to the folders zone (ADR 0122); join-memory to the join zone and snapshot-memory to
the snapshot zone (ADR 0132); folders-memory to the folders zone and land-memory to the land zone (ADR 0142).
Depending on wuji-types, wuji-api and their traits never pulls in git, a file, a process or the clock.

## wuji-types (data)

- **What moves in.** Every type gitio's public surface exports, with the pure methods each has:
  - `Oid`, with parse, as_str, Display, is_zero (true only for an id of all zeros) and short_id (the first 12 hex
    digits, the `<short id>` and `<id>` of every answer line, SPEC-cli 02; it replaces cli's absorb short_id,
    house rule 1);
  - `GitError`, with display, is_killed_by_signal, is_unavailable, is_identity_unknown (ADR 0108), is_unreachable
    and is_pre_push_refusal (ADR 0128, SPEC-gitio "Reading a remote's failure"), refusal and signing_failed. is_identity_unknown is true when git's stderr holds any of `Author identity unknown`,
    `Committer identity unknown`, `unable to auto-detect email address` or `empty ident name`;
  - the stderr texts a GitError is made with and read by, one copy each so maker and reader cannot drift (house
    rule 1): `UNAVAILABLE_STDERR` (`git could not be run`, with `UNAVAILABLE_REASON_PREFIX`), which gitio gives for
    a git that could not be run or was stopped and is_unavailable reads; and `NOT_A_REPOSITORY_STDERR`
    (`fatal: not a git repository`, code 128), which gitio gives for ccvcslib's NotAWorkingCopy and reads in its
    gone-folder check (with no args, answered as no_folder when the folder does not stand), and git-memory gives outside every worktree (git_dir and toplevel; "git-memory" below)
    (Orc #28464);
  - `ConfigSetting {value, scope, origin}` (ADR 0108): a config key's value as git uses it, the ConfigScope it came
    from and the file that set it. `HooksPathSetting` is a type alias of ConfigSetting; the alias goes in the
    set that removes the re-exports ("The re-export", below);
  - BaselineQuery, CommitInfo, ConfigScope, EntryKind, Exclude, FetchRefOutcome, FolderMoveOutcome,
    HookedCommitOutcome, HookedCommitRefusal, IndexTreeError, MergeTreeOutcome, NestedPin,
    OperationLabel, PatchId (with parse and as_str), PathKind, Person, PushLease, PushOutcome, PushRef,
    PushRefusal, RefUpdate, ReplayOutcome, SigningFailed, StatusPaths, TreeEntryError, TreeEntryKind,
    TreeWithPathsAnswerError, TreeWithPathsRefusal, UpdateRefsOutcome, Version (with parse and the floor), Worktree;
  - the pure path functions `path_text` and `git_path`;
  - `git_reads_absolute(text: &str, windows: bool) -> bool` (ADR 0183), the one judge of whether git reads a path it
    was given as text (a hooks path, a chain's folder, a worktree's gitdir) as absolute. Off Windows: it starts with
    `/`. On Windows: it starts with `/` or `\` (rooted on the current drive, as git reads it), or with a drive
    letter, `:` and a slash or backslash; `C:x` and every other form are relative. Callers pass `cfg!(windows)`:
    wuji-types' chain_base and resolve_chain, gitio's admin_dir_of, and land, whose windows_absolute it replaces
    (house rule 1, Orc #28842). A row table holds both rules on every platform;
  - the line diff join used, moved down so git-memory's patch_id shares it: `split_lines(bytes) -> Vec<&[u8]>`
    (each line keeps its `\n`; a last line without one is a line), `LineHunk {old_start, old_count, new_start,
    new_count}` (0-based line numbers) and `line_diff(old, new) -> Vec<LineHunk>`, a Myers shortest edit over
    split_lines' lines, its hunks in order, none for equal inputs.
- **What moves in from oplog (wave 2).** The data the op log's store traits answer with: `OplogError`,
  `LockError`, `LockRecord`, `RefMove`, `PidState`, `RecoverStopped { closed, error }` (wave 5, ADR 0149; what
  LogOps' recover answers when it stops), and `RenameError`, which the rename's folder step (oplog-files)
  and refs step (oplog) both answer, each as SPEC-oplog defines it, with its Display and pure
  methods (LockError's removed_guards and with_removed_guards among them). oplog re-exports them, as gitio does its
  own, until the set that removes the re-exports ("The re-export", below).
- **What moves in from oplog (wave 5).** `recover_fold`, the one fold over the open intents that oplog's recover
  and recover_kind and LogMemory's recover all run, over GitRefs (ADR 0149, ADR 0159). It is a move of oplog's two
  copies, with no new behaviour ("oplog-memory" below).
- **What moves in from oplog (wave 3).** The data in the op log callers' trait (LogOps, below) and what its callers
  read of a record: `Op`, `OpRecord`, `OpPhase`, `OpResult`, `ApplyOutcome`, `ValuedOutcome`, `ValuedRecord`,
  `OpLog` (the log as read), `ValuedLog`, `ProtectedRef`, `ChangeId` and `ChangeIdError`, `LockName` with
  `MAX_NAME_BYTES`, `HeldLockError`, and `WujiTrailers` with `WujiTrailerError` and the eight trailer key constants
  that pick_wuji_trailers and squash_of_value read (the four `WUJI_*`, `WUJI_REQUEST` made public, and the four
  `OLD_*`). Each type's impls (Display, Error, parse, as_str, the byte forms) move with it. The
  pure functions their callers use move with them: `folder_id_is_valid` and `zone_is_valid`; the JSON reader and
  writer (`JsonValue`, `JsonError`, `parse_json`, `parse_json_string`, `write_json_string`); and the trailers' text
  work (`pick_wuji_trailers`, `wuji_trailer_pairs`, `trailer_value`, `squash_of_pair`, `squash_of_value`). A
  trailer function that reads or writes a commit through git (`read_wuji_trailers`, `write_wuji_trailers`) keeps
  only its pure part here, over the pairs GitObjects' `trailers` answers and `with_trailers` takes; its caller
  makes that git call itself. oplog re-exports all of it under today's names until the set that removes the
  re-exports ("The re-export", below), as it does wave 2's.
  - **What stays in oplog.** read_wuji_trailers and write_wuji_trailers, for land and cli until their waves. In
    wave 3 folders' remake_orphans, join's partner_side and snapshot's save_snapshot_onto call `trailers` or
    `with_trailers` and the pure part themselves. OpRecord's JSON encode and decode, the op log's own format,
    until wave 5 moves them here with encode_marked_record (below).
  - **The lock rules move (wave 3, Orc #19376).** LogMemory needs them too (house rule 1), so these move from
    oplog's locks module to wuji-types as pure free functions, since a type in wuji-types takes no inherent impl from
    oplog:
    - `lock_file_name(&LockName) -> Result<String, LockError>`, with BadName for an invalid zone or folder id;
    - `lock_name_is_queued(&LockName) -> bool`: Join, Folders and Folder queue;
    - `lock_wait_bound(&LockName, wait: Duration) -> Option<Duration>`, decide_lock_wait's bound pick: Oplog its
      10 s bound, a queued name the `wait` asked, and Land and Rename None, refused at once.

    - `LockStaleness { Stale, Held }` and `decide_lock_staleness(holder: &LockRecord, this_host: &str, state:
      PidState) -> LockStaleness` (WO-gitio-dead-name-home, ADR 0152): a holder on another host is Held, a host
      differing only by a `.local` suffix or a trailing dot counting as this one; on this host Dead and Zombie are
      Stale, Alive with both starts known and different is Stale, and Alive otherwise is Held, so with either
      start unknown only death or a zombie makes a holder stale (SPEC-oplog WO-oplog-3). oplog's lock taking
      and takeover and oplog-memory's clear_dead_locks all judge a holder by it.

    oplog's decide_lock_wait keeps its retry decision and calls lock_wait_bound for the bound. The sibling tests
    move with them as wuji-types zuts.
  - **The decisions the op log and its stand-in share (wave 3).** oplog's Log and LogMemory (below) both call these
    pure functions, so both decide alike (house rule 1):
    - `check_protected_moves(moves: &[RefMove], protected: &[ProtectedRef], read_ref, merge_base) -> Result<(),
      OplogError>`. For each move of a protected ref, it reads the ref's current value through `read_ref` and, when
      the move goes somewhere new and not to zero, their merge base through `merge_base`. Then it judges the move by
      protected_move_verdict. A move of a ref not in `protected` is not judged. A git failure in either read is
      OplogError::Git, and the first refused move is its error.
    - `recovery_outcome(decision: RecoveryDecision, op_id, key) -> Result<(OpPhase, OpResult), OplogError>`: the
      phase and result recover closes an intent with. Done is (Done, Moved). Failed is (Failed, NotMoved) naming
      each ref with the value it holds. Mixed is OplogError::Mixed with the op id, key and refs, so the intent
      stays open.
  - **The full ref name rule (ADR 0129).** `check_full_ref_name(refname: &str) -> Result<(), NotFullRefName>` is Ok
    exactly when `refname` starts with `refs/`, as written: no trimming, and no case folding, so `Refs/x` and
    ` refs/x` are refused. `NotFullRefName` is a unit struct (Debug, Clone, Copy, PartialEq, Eq, std Error) whose
    text is `not a full ref name`. check_ref_moves calls it after its empty and NUL checks, and its text is
    BadMove's reason. git-memory calls it for its own full-name checks (WO-gitio-ff-mmvl-refs): its ref reads
    (read_ref, and rev_parse for a name under `refs/`) and disk_usage_only, refusing with GitError::refusal and the
    text `not a full ref name: <name>` (disk_usage_only quotes the name), so the rule has one home (house rule 1). Both are exported at the crate root
    (Orc #28467).
  - **A landing's name.** `landing_name(zone: &str, request: Option<&str>) -> String` is `<zone>/<request>` with a
    request and `<zone>` without: how land names a landing's target and verbs names a partner in its lines.
    land's own landing_name and verbs' partner_label each held a copy of this rule; both call this one and keep no
    copy (house rule 1; gitio fix-forward on 889eec2b6, Orc #28595). Exported at the crate root.
  - **The emptied-commit rule (ADR 0129).** Every commit-by-commit replay drops a commit that a replay empties,
    and keeps one that was already empty at its source. join's private dropped_as_emptied and git-memory's replay
    each hold a copy of that rule today. It moves to wuji-types as `dropped_as_emptied<E>(merged_tree: &Oid,
    running_tip_tree: &Oid, source_tree: &Oid, parent_tree: impl FnOnce() -> Result<Oid, E>) -> Result<bool, E>`.
    It is true when `merged_tree` equals `running_tip_tree` and the source commit's parent's tree differs from
    `source_tree`. `parent_tree` is called only when the first holds, so a caller reads the parent only then, as
    join does today. Its error is the caller's own. join's replay and git-memory's replay both call it, and
    neither keeps a copy.
    - Which commits git-memory's replay gives to it: single-parent and root commits, after refusing any merge
      commit, as git 2.54.0 does (git-memory, "Merges", below). join's refusal of root commits and of every
      merge commit but a bridge merge, which its replay re-makes (SPEC-join WO-join-1, ADR 0153), is unchanged here.
    - Its zut moves with it: the four tree cases, and `parent_tree` not called when the merged tree differs.
  - oplog's own code imports what moved from wuji-types; its re-exports serve callers outside it.
  - The sibling tests of what moves leave oplog with it and are written as wuji-types zuts by their conditions, in
    the same set.
- **What moves in from folders, snapshot and join (wave 3).** The answer types of the functions that move into
  wuji-system (below): `ChildExit` (snapshot's formatter run) and the answers of the folder functions FileSystem
  replaces. A type the crate's own callers read stays in that crate and is re-exported from there.
- **What moves in from join, snapshot and oplog (wave 4, ADR 0132).** The data land reads in the answers of
  JoinOps, SnapshotOps and LogOps (below), each with the impls it has (Display, Error, Clone, Eq as today):
  - from join: `Receipts`, `Settled`, `MappedCommit`, `MappedReplay`, `ReplayResult`, `JoinError`, `JoinRunError`,
    `MarkedFile` and `OpenRequest`;
  - from snapshot: `GroupRunEnd`, `CommitPathsOutcome`, `CommitPathsFailure` and `CommitPathsError`;
  - from oplog: `RemoteIntentOutcome`, `IntentClose`, `MarkedRecord` and `MarkedLog`.

  JoinError's and JoinRunError's Display, Error and From impls move with them, since the orphan rule keeps join
  from implementing those on a wuji-types type.
- **A continue's line (ADR 0155; SPEC-join WO-join-1 "A continue walks first parents too").**
  - `ContinueLine { replay: Vec<Oid>, not_replayed: Vec<Oid> }`, Clone, Debug, Eq. `replay` is the saved
    remaining commits on the line, in saved order. `not_replayed` is the rest, in saved order: a bridge's
    partner commits.
  - `JoinError::PausedOffLine { paused: Oid, tip: Oid }`. Its Display is `<short id of paused> is a partner's
    commit a bridge merge keeps, so its resolution is not replayed`. Wherever it arrives, cli answers it exit 3,
    outcome `refused`, nothing moved, with the state and the folder's files kept, and the fresh-replay next SPEC-join
    gives ("Its way out is a fresh replay from the same tip"). `tip` is the tip that next names.
    It arrives as JoinRunError::Replay in a request's resolve and as ZoneResolveError::Join in a zone's resolve.
    No other error type gains a variant for it.
  - **The not-replayed commits are carried in the answers.** JoinAnswer's `Rebased` and `Conflicted` each gain
    `not_replayed: Vec<Oid>`. ZoneResolved's `Moved` gains `not_replayed: Vec<Oid>`, and `Paused(ZoneReplayPause)`
    becomes `Paused { pause: ZoneReplayPause, not_replayed: Vec<Oid> }`. Each list is empty except on a continue that
    dropped commits: every plain join, and every continue of a pause saved after ADR 0154, answers it empty.
    MappedReplay is
    unchanged: the line is settled before the continued replay runs.

  The pure functions their callers share move with them (house rule 1):
  - `decide_group_run_end(io::Result<ChildExit>) -> GroupRunEnd`, with `FORMATTER_STDERR_CAP`. snapshot's
    run_in_group keeps calling it for the formatter. land's bisect calls `runner.run` and then it, as wave 3's
    callers of read_wuji_trailers make the git call themselves (ADR 0122). run_in_group stays in snapshot.
    wuji-system's runner caps the stderr it reads by FORMATTER_STDERR_CAP and drops its private STDERR_CAP (the
    same 4096), so the cap has one home.
  - `open_intents` and `open_marked_intents`, with `open_intents_in`, the walk they share, and `op_label` with
    `WUJI_OP_ENV`.
  - `remote_intent_verdict(records, key)` and `close_intent_record(records, op_id, close, at)`, with what they call
    (`open_intents_in`, `find_done_in`, and `close_record`, which close_intent_record calls): the decisions oplog's
    open_remote_intent and close_intent make over the marked log, so LogMemory makes them alike.
  - `outside_path`, the named-path text check SnapshotMemory (below) refuses by, as snapshot's commit_paths.
  - `onto_found` and `tip_found`, the two checks a replay makes first, which JoinMemory (below) makes as join does.
  - `hooked_refusal_text(&HookedCommitRefusal) -> String`, the words a hook's refusal reads in. CommitPathsFailure's
    Display, which moves, calls it, and so does snapshot's SaveError Display, which stays in snapshot and calls it
    from wuji-types. snapshot keeps no copy.

  Their sibling tests move with them as wuji-types zuts. join, snapshot and oplog re-export what moved under
  today's names, as wave 4's members are built, until the set after wave 4 that removes every re-export ("The
  re-export", below). land imports all of it from wuji-types.
- **What moves in from folders, land, join, snapshot and oplog (wave 5, ADR 0143).** verbs depends on wuji-types
  and wuji-api only (SPEC-cli "Wave 5"), so every item it names from below the traits lives here. Each type moves
  with the impls it has (Display, Error, Clone, Eq, From, as today) and with every type it holds (a variant's
  payload, a field's type) that is not there already, such as folders' BelowFloor with FolderError (ADR 0147);
  each function moves with what it calls; and the sibling tests of what moves become wuji-types zuts by their
  conditions, in the same set.
  - **The types and constants** in the wave 5 methods' arguments and answers (the tables below), and every other
    type and constant cli's code names from those crates today, as the set's survey lists them:
    - from join: AbsorbAnswer, AsZone, BaseJoinAnswer, BaseJoinWith, Fold, JoinAnswer, Joining, Left, LeftPartner,
      OverlapPair, Partner, PartnerMerge, PartnerName, PartnerSide, PausedJoin, ReleaseAnswer, RequestBase,
      ResolutionsPutBack, ResolvedBase, RestoredJoin, JOIN_STATE and FOLDER_TREE, and join's RecordedBase as
      `OpBase` (below);
    - from snapshot: Formatter, FormatterResult, FormatterRun, RefusedFile, RefusedPath, SaveError, SaveOutcome,
      SaveRule, SavedChange, SavedPath, SavedState, SavedWithSnapshot, SnapshotError, SnapshotOutcome,
      SnapshotTarget and DEFAULT_SIZE_CAP;
    - from folders: AttemptsStopped, ConeSet, ContentOn, DiskReport, Dropped (drop_request's; the crate-private
      one in attempts stays), FolderDisk, FolderError, FolderKind, FolderLeft, FolderRecord, HeldFolder, HeldReason,
      ListedRecord (ADR 0167), LockWait, NeedLog, NeedRecord, Needed, PlanError, Presence, RecordedBase, RemakeStopped, Removed,
      RequestPartner, RestartZone, Restarted, SetAside, SetAsideLeft, SetAsideSwept, SkipKind, SkippedFolder,
      SweepBuildOutcome, SweepEstimate, SweptRefs, UnsavedCounts and UnsavedOrSkipped; DEFAULT_BUILD_DIR,
      DEFAULT_FLOOR_BYTES and TRYSNAP_REF_PREFIX. FolderSetup stays in folders: the make methods build it (below);
    - from land: AfterPublishError, Backup, BackupError, BatchBackOutAnswer, BatchLandAnswer, BatchMember,
      BisectAnswer, BisectError, BisectNotFound, BisectReport, ChainError, CheckedPublish, CommitFilesAnswer,
      CommitFilesError, Culprit, CulpritError, EvidenceChecked, EvidenceEntry, EvidenceError, EvidenceFile,
      EvidenceGap, EvidenceRecord, EvidenceRule, EvidenceStage, GuardChainState, GuardError, GuardFile, GuardHook,
      GuardRemoved, GuardState, GuardVerdict, HookState, HookedCommitFilesCommitError, HookedCommitSquashError,
      HooksPathError, HotfixJudged, HotfixOutcome, HotfixRefusal, HotfixRule, LandError, LandRefs,
      LandingRequest, LandingStateError, Probe, ProbeOutcome, PromoteError, Promoted,
      PublishAnswer, PublishError, PublishJudged, PublishOutcome, PublishRecordedError, RecordEvidenceAnswer,
      RefFacts, RereviewAnswer, RereviewError, Restored, ResolvedLandAnswer, SharedHooksPath, Squash, SquashAnswer,
      SquashError, SquashPart, SquashPartAnswer, SquashPartError, SquashRequestAnswer, SquashRequestError,
      TestCommand, WithdrawAnswer, WithdrawError, WouldMerge, WouldMergeWith, ZoneMove, ZonePauseError,
      ZoneReplayPause, ZoneReplayState, ZoneRequests, ZoneResolveError and ZoneResolved;
    - from oplog: HistoryFilter, OpCaller and JOIN_WAIT_DEFAULT. LockRequest stays in oplog: verbs takes its locks
      through LogOps' with_lock_notifying, whose arguments are the request's parts;
    - from gitio: MergeRules, which verbs' Config holds (ADR 0147). gitio's `Git::with_merge_rules` takes it from
      here.
  - **Every pure function verbs calls**, with the private functions it calls. A pure function is never a trait
    method: verbs reaches it here, and a stand-in would have nothing to stand in for (house rules 1 and 3):
    - from join: recorded_base and tree_refusal;
    - from snapshot: snapshot_ref_name, refused_paths, refusing_pattern, sentence_refusal and left_out_by_folder;
    - from folders: attempt_branch, attempt_path, attempts_of, check_need_paths, gaps, request_branch,
      requests_made, snap_ref, sparse_paths and zone_branch;
    - from land: guard_decide_with_packs, with guard_decide, which it calls and which holds the evidence-record rule
      (SPEC-land 06; guard_decide_with_evidence and guard_decide_with_hotfix go, ADR 0160); decide_chained_hook, decode_zone_replay_state, evidence_items_text,
      is_evidence_name and squash_part_refs_joined; and the checks land, land-memory and cli all make, one copy each
      (house rule 1, Orc #28889): is_evidence_detail (true when the detail holds no `\n` and no `\r`),
      check_backup_host (an empty host or one holding `/` is BackupError::BadHost) and check_protected_branch (a
      branch not in the protected list is PromoteError::NotProtected);
    - from oplog: encode_marked_record, history_matches, find_undo_target, plan_restore and
      recovery_close_valued. encode_marked_record is the op log's line format, so that format moves whole with it:
      OpRecord's JSON encode and decode, the valued and marked forms included, so it keeps one home. An oplog item
      that does what an item moved in an earlier wave does does not move: oplog deletes it and its callers call the
      moved one (find_done_record, deleted for wave 4's find_done_in).
  - **What LogMemory needs to answer alike** (ADR 0147). LogMemory answers undo and restore as oplog's Log does
    (below), so the pure steps of undo_in and restore_in move too, and Log and LogMemory each call them in the
    twins' order: plan_undo, value_as_of_op with its done_moves walk, value_after_move, zero_oid_like,
    refuse_evidence_moves with EVIDENCE_PREFIX, name_moves and caller_op. The same holds for any other pure step a
    wave 5 LogOps twin takes that LogMemory needs: it moves, and neither crate keeps a copy (house rule 1).
  - **One name, one item.** wuji-types exports at its root, so two moved items cannot share a name. join's
    `RecordedBase` (what a join op recorded: Recorded, NotRecorded or Unreadable) becomes `OpBase`; folders'
    `RecordedBase` (a folder record's base) keeps its name.
  - **No re-export.** The crates the items leave import them from wuji-types, as land, verbs and cli do ("The
    re-export", below).
  - **Who writes and who deletes** (ADR 0147). gitio's member writes each item in wuji-types with its sibling
    tests as zuts. The crate the item leaves deletes its copy and that copy's sibling tests in the same set, and
    calls the item from wuji-types. A case in that crate's zits that calls only moved pure functions is a zut of
    what moved: it moves with them to wuji-types. A case that drives the crate's own functions through the
    stand-ins stays where it is, its imports changed. A case a wuji-types zut already proves is deleted.
- **`realpath_forgiving` moves in from gitio (wave 3)** as its pure walk:
  `realpath_forgiving(path: &Path, canonicalize: impl Fn(&Path) -> io::Result<PathBuf>) -> PathBuf`. It answers as
  gitio's answers today (SPEC-gitio): the longest prefix `canonicalize` accepts, in git's form (`git_path`), with the
  components past it appended as written; the path as given when no prefix is accepted; on Windows a UTF-8 answer
  with forward slashes. It never fails. gitio calls it with std's canonicalize for its own uses, and its public
  realpath_forgiving goes: folders and cli reach it through FileSystem (below). Its tests are wuji-types zuts with
  a canonicalize the test gives.
- **What stays in gitio.**
  - `SystemVersion`, which only gitio's own `version` reads.
  - Every conversion from a ccvcslib answer (`*_from_vcs`, the GitError a VcsFailure gives, and the like). They
    become plain functions in gitio, since wuji-types does not depend on ccvcslib.
- **An Oid is made outside wuji-types only by `Oid::parse`.** gitio makes its ids through it.
- **The re-export.** gitio re-exports these items (`pub use wuji_types::...`), so a crate that imports them from
  gitio builds unchanged.
  - Each crate's wave changes its imports to wuji-types.
  - One set after wave 4 removes every re-export of an item that moved to wuji-types in waves 1 to 4 (gitio's,
    oplog's, and those of folders, snapshot and join), and changes the imports of their remaining callers in cli and
    land to wuji-types in the same set (ADR 0141). No re-export is added after wave 4.
- **Dependencies:** std only.

## wuji-api (interface): the git traits

- **What the methods are.** Each method has the name, arguments and answer of gitio's method of the same name
  (SPEC-gitio, SPEC-gitio-3). A caller changes nothing but the import. The traits are cut by subject, so a function
  states what it touches, and a stand-in needs only those.

  | Trait | Methods |
  |---|---|
  | GitRepo | repo (the folder each call works in, `&Path`), at (the same kind of handle on another folder, as `Git::new` gives), common_dir, git_dir, toplevel, hooks_path, hooks_path_setting, config_setting (ADR 0108), version, output_chars |
  | GitRefs | read_ref, list_refs, rev_parse, check_ref_format, update_refs, update_refs_labelled |
  | GitObjects | commit_info, object_bytes, trailers, with_trailers, tree_of, tree_entry, tree_entry_kind, tree_entry_typed, write_blob, tree_of_files, tree_with_blobs, tree_with_paths_answered, commit_tree, disk_usage_only (wave 3, `refs: &[String]`, SPEC-gitio; Orc #19307) |
  | GitHistory | is_ancestor, merge_base, rev_list, first_parent_list, changed_files, patch_id, range_diff_ranges, merge_tree, replay, replay_available |
  | GitFolder | head, put_on_branch, status_paths, path_kind, index_tree, set_index, folder_move_with_receipts, write_blob_paths, snapshot_tree_excluding, commit_with_hooks, is_sparse, sparse_add, sparse_list, sparse_off, sparse_set, nested_pins, worktree_add, worktree_list, worktree_remove, worktree_fill, maintenance |
  | GitRemote | fetch_ref, ls_remote, push_labelled, remote_push_urls |
  | GitAll | GitRepo + GitRefs + GitObjects + GitHistory + GitFolder + GitRemote, with a blanket impl for every type that implements all six |

- **Object safety.** Every trait is object safe, save `at`, which is `where Self: Sized`. So a caller may hold
  `&dyn GitAll`, and a logic function names the traits it needs as bounds (`G: GitRefs + GitObjects + ?Sized`).
- **No caller, no method.**
  - `push` and `range_diff` have no caller anywhere (Coord-gitio's survey, 2026-12-17, develop 62e33238). They are
    in no trait, and gitio deletes them with their rows (SPEC-gitio).
  - `system_version` has no caller outside gitio. It is in no trait and stays private to gitio, which `version`
    asks.
- **Later waves.** join's `ReplayGit` and `ReplayGitFake` are replaced by these traits and git-memory in wave 3,
  and deleted there. The op log's store traits join wuji-api in wave 2 (below). The trait each logic crate gives
  the crates above it joins wuji-api with its first users (ADR 0122): the op log's (LogOps) in wave 3, whose crates
  call it; join's and snapshot's in wave 4, when land moves; folders' and land's in wave 5, when `verbs` does. No
  trait comes before a caller of it.
- **Dependencies:** wuji-types and std.

## wuji-api (interface): the op log's store (wave 2)

oplog's logic reaches the disk, the processes, the clock and the random source only through these traits. Each is
object safe.

| Trait | Methods |
|---|---|
| OpLogFile | `path() -> &Path` (for messages); `read() -> Result<Option<Vec<u8>>, OplogError>`, the whole log, None when there is no log; `read_back(visit: &mut dyn FnMut(&[u8]) -> bool) -> Result<(), OplogError>`, each line without its `\n`, newest first, until visit answers false (a last line with no `\n` is visited as it is; no log visits none); `append(record: &[u8]) -> Result<(), OplogError>`, one record line in one write, its `\n` added, starting on a line of its own after a torn tail, making the folder and the file when absent |
| LockFiles | `path(name) -> PathBuf` (for messages); `publish(name, text) -> Result<bool, LockError>`, an exclusive create whole or not at all, false when the name is there, making the locks folder when absent; `read(name) -> Result<Option<String>, LockError>`; `remove(name) -> Result<bool, LockError>`, false when absent; `list() -> Result<Vec<String>, LockError>`, every name there, sorted |
| PidProbe | moved from oplog as SPEC-oplog WO-oplog-3 gives it: `pid_alive(pid) -> bool`, `pid_state(pid) -> PidState` with its default |
| ThisProcess | `pid() -> u32`; `host_name() -> Result<String, LockError>`, judged as SPEC-oplog WO-oplog-3 says (HostUnknown otherwise) |
| Clock | `unix_nanos() -> u128`, time since the Unix epoch (0 before it); `monotonic() -> Duration`, since a fixed start of the clock's own; `sleep(Duration)` |
| Entropy | `fill(bytes: &mut [u8]) -> Result<(), std::io::Error>`, random bytes, or the source's failure |

- **A name in LockFiles** is a file name in the store's locks folder, made by oplog: a lock, a takeover guard, a
  reap guard or a wait ticket (SPEC-oplog WO-oplog-3, WO-oplog-5). The trait judges no name. A temp file used to
  publish is the implementation's own and never listed.
- **OplogStore.** `wuji_api::OplogStore<'a> {log, locks, pids, process, clock, entropy}`, each field a public `&'a
  dyn` of its trait, Copy. It is everything oplog's logic asks of the store, passed as one value. A caller that
  must give its own probe builds one with `OplogStore { pids, ..store }`.
  - **The old folder (wave 5, ADR 0147).** It gains `old_folder_left: Option<&'a Path>`, the pre-rename store
    folder when it is there and the new one is not (SPEC-oplog "The rename's move"), so the refs step's twin reads
    it from the store, not from a path. oplog-files fills it when `Files::at(common)` is made, from its
    old_folder_left(common), which the program makes after it runs move_store_folder; `Files::of_lock` and
    oplog-memory's store give None, oplog-memory's unless the test sets a folder.
- **What is not here.** The callers' trait over oplog's own functions is LogOps, below (wave 3).

## wuji-api (interface): the op log for its callers (wave 3)

folders, snapshot and join reach the op log only through `LogOps`. One value of it is bound to one store and one
repository: the implementation holds the git handle and the store, so no method takes either.

| Method | Answers as oplog's |
|---|---|
| `apply(op)` | apply_in |
| `apply_with_values(op, values)` | apply_with_values_in |
| `apply_protected(op, protected)` | apply_protected_in |
| `apply_protected_with_values(op, protected, values)` | apply_protected_with_values_in |
| `apply_protected_with_step(op, protected, values, step)`, `where Self: Sized` | apply_protected_with_step_in |
| `recover() -> Result<Vec<OpRecord>, RecoverStopped>` | recover_in. From wave 5 (ADR 0149) a recover that stops on an error answers `RecoverStopped { closed, error }`, a wuji-types type beside OplogError: `closed` holds every record it appended for an intent it did close (done or failed), in log order, and `error` is the first error in order, as recover answered before. A refusal before any intent is settled (the `oplog` lock held, a log that cannot be read) has `closed` empty |
| `with_lock_waiting(name, key, wait, work)`, `where Self: Sized` | with_lock_waiting_in |
| `with_lock_notifying(name, key, wait, notify, work)`, `where Self: Sized` | with_lock_notifying_in |
| `open_intent(op_id)` | open_intent_in |
| `read_op_log()`, `read_valued_log()` | read_op_log_in, read_valued_log_in |
| `new_op_id()`, `new_change_id()` | new_op_id_in, new_change_id_in |
| `unix_now() -> u64` | the store clock's whole seconds, as oplog's unix_seconds(store) answers. oplog-files' own `unix_now()`, which reads the system clock for its other callers, is unchanged |
| `pids() -> &dyn PidProbe` | the store's PidProbe, for a caller that judges a holder itself |
| `with_lock(name, key, work) -> Result<T, HeldLockError<E>>`, `where Self: Sized` (wave 4) | with_lock_in |
| `open_remote_intent(op, remote)` (wave 4) | open_remote_intent_in |
| `close_intent(op_id, close)` (wave 4) | close_intent_in |
| `read_marked_log()` (wave 4) | read_marked_log_in |
| `host_name() -> Result<String, LockError>` (wave 4) | the store's ThisProcess host_name, judged as SPEC-oplog WO-oplog-3 says |

- **Wave 4's methods** are what land calls of the op log that wave 3's callers did not (ADR 0132): its plain lock,
  its remote intents and the marked log it reads them from, and the host it names in a backup.

- **The methods are the twins'.** Each has the arguments and answer of the oplog function named, without `git` and
  `store`. A method whose work or step is a closure is `where Self: Sized`; the rest are object safe. So a logic
  function takes `log: &L` with `L: LogOps + ?Sized` where it calls only the object-safe methods, and `L: LogOps`
  where it takes a lock or a step.
- **A function that took `pids`** takes them from the log (its store's probe) and drops the argument. A function
  that took `common` only to reach the op log drops it too.
- **A held lock** answers through LogOps as through the twin: `HeldLockError::Lock(LockError::Held { holder })`,
  HeldLockError keeping its error parameter in wuji-types.
- **The real one: `oplog::Log<'a, G: ?Sized>`**, made by `Log::new(git: &'a G, store: OplogStore<'a>)`, with `G`
  bound by the git traits oplog's twins need (GitRefs, GitHistory, GitObjects). Each method is one call of its twin.
  It lives in oplog, the logic it calls.
- **Where the store comes from.** The program builds it as oplog-files gives it (`Files::at(common).store()`). oplog
  re-exports oplog-files' `Files` with its path forms, so land, not converted until wave 4, builds a Log with no new
  allowlist line. From wave 5 the program takes `Files` from oplog-files itself, and the re-export goes with the
  path forms (SPEC-oplog "Wave 5").
- **The stand-in: `oplog_memory::LogMemory`** (below).
- **Three free functions (wave 5, ADR 0149, ADR 0183).** `check_restore_ref_names<G: ?Sized + GitRefs>(git: &G,
  refs: &[String]) -> Result<(), OplogError>` runs wuji-types' name_moves, then check_ref_names with the git's
  check_ref_format. `read_ref_value<G: ?Sized + GitRefs>(git: &G, refname: &str) -> Result<Option<Oid>, OplogError>`
  is the git's read_ref, its error OplogError::Git. Log and LogMemory both answer the LogOps methods of the same names
  with one call of these. `list_old_refs<G: ?Sized + GitRefs>(git: &G) -> Result<Vec<(Oid, String)>, GitError>` is
  the git's list_refs of `OLD_REFS`, then of `OLD_BACKUP_REFS`, in that order, the refs the rename's refs step moves;
  oplog's move_old_refs_in and oplog-memory's move_old_refs both call it, and keep no copy (Orc #28664). They live in
  wuji-api because it is the lowest crate their callers reach that knows GitRefs: wuji-types is std only and holds no
  trait (house rule 1). No other free function lives in wuji-api. Each has its own zut over git-memory.

## wuji-api (interface): files and processes (wave 3)

folders, snapshot and join reach the disk and other programs only through these two traits. Both are object safe.

- **`FileSystem`.** Paths are absolute; the trait judges no path and knows no layout. A path is a `Path`, never
  text, as wuji-types' answers carry paths (`StatusPaths::conflicted` is `Vec<PathBuf>`): on Unix any bytes. So
  git-memory and system-memory hold a path as given, and a Unix test can make one that is not UTF-8.
  - **Links.** read and list follow a link as std does: a link to a file reads the file, and a link to a folder
    read answers the error reading a folder gives. entry, remove_file, remove_tree and rename act on the link
    itself.
  - **Errors.** Each answer that can fail is `std::io::Result`, the error kept as the system gave it (kind and raw
    OS code), so a caller words it as it does today: the path in the words is the caller's to add.

  | Method | What it does |
  |---|---|
  | `read(path) -> io::Result<Option<Vec<u8>>>` | the whole file; None when nothing is there |
  | `write_whole(path, bytes)` | the file whole or not at all: a temp file beside it, then a rename over it, making its parent folders |
  | `append_line(path, bytes)` | one line in one write, its `\n` added, on a line of its own after a torn tail, making the file and its folders; then the file and its folder are synced, as folders' need log syncs them today |
  | `remove_file(path) -> io::Result<bool>` | false when nothing is there |
  | `rename(from, to)` | one rename, as the system gives it (a non-empty folder in the way is its error) |
  | `create_dir_all(path)` | |
  | `list(dir) -> io::Result<Option<Vec<OsString>>>` | the names in a folder, sorted; None when the folder is not there |
  | `entry(path) -> io::Result<Option<EntryFacts>>` | what is at the path, not following a link: its kind, `FsEntryKind { File, Folder, Link, Other }` (EntryKind already names a git tree entry), its length, and for a link its target. EntryFacts and FsEntryKind are in wuji-types |
  | `remove_tree(path) -> io::Result<bool>` | a folder and all it holds, a link as a link; false when nothing is there. A folder at `path` whose listing is refused (a mode-000 folder; a stand-in's folder marked unreadable) is refused with PermissionDenied and nothing removed, as std's remove_dir_all answers; entry still answers it, since its own facts can be read (Orc #28970, folders #28961). A listing-refused folder deeper inside answers an Err, and what is left is unspecified: the real walk may remove its siblings before it meets it, and a real mode-000 folder's children are denied where the stand-in still answers them, so only the target case is shared and no case relies on what is left (folders #29008) |
  | `clone_tree(parent, folder, dir) -> BuildDirClone` | one build dir of clone_build_dirs: everything clone_build_dir does today for `dir` (relative to both folders), answering its BuildDirClone, moved to wuji-types. The walk is made on descriptors so that nothing put in place by name afterwards is cloned, so the walk and the refusals it meets (a symlinked ancestor on either side, a symlink at the dir in the parent, an unopenable holder; a symlink at the dir in the folder is something there already, so Kept, SPEC-folders WO-folders-3) belong to the implementation, never to the caller. folders keeps the loop over the build dirs and its default list. A pure decision both implementations make (the outcome from what each side holds, a refusal's words) goes to wuji-types, so the stand-in answers Absent, Kept and Refused as the real one does. A Refused's words come from wuji-types, one function each, named at the crate's root (`wuji_types::ancestor_refusal` and so on; the files sit in its private `system` module), so both implementations give the same bytes (Orc #29445, gitio nlooovql#1): `ancestor_refusal(dir, parent_link, folder_link) -> Option<BuildDirClone>`, the Refused for a symlinked ancestor, the parent's side named first when both are links; `clonefile_refused(why)`, `clonefile refused: <why>`; `clone_holder_not_made(holder, why)`, `could not make <holder>: <why>; nothing copied`; and `clone_folder_not_opened(folder, why)`, `could not open <folder>: <why>; nothing copied`. Their bytes are those wuji-system's clone_tree already printed. Beside them, `wuji_types::DENIED`, the text `Permission denied (os error 13)`: the one copy of the denial text a stand-in gives for a folder marked unreadable, on every host, as macOS words error 13, never the host's own decoding of it. system-memory and git-memory's TestFiles both use it, in a Refused's why and in every other marked-folder denial (Orc #29571, #29562) |
  | `measure_tree(path, skip) -> io::Result<TreeSize>` | folders' measure_tree, with `skip` as it takes it and TreeSize moved to wuji-types; folders words the io error as its FolderError today. A link, a Windows junction included (std's is_symlink), counts as the length of the text read_link gives; its target is neither counted nor walked, and its own modified time counts toward newest. An entry the walk listed that answers not found when the walk reads it (its facts, or the listing of a folder it listed) is gone mid-walk, as on a live build: it counts zero bytes and no time, nothing below it is walked, and the walk goes on. Any other error stays the error, and names the entry that failed (ADR 0157): both file systems answer an io::Error of the same ErrorKind whose text is `<the entry's path>: <the io error's own text>`, the entry being the one whose facts or listing failed (`path` itself when it is the one). Both build it with wuji-types' one pure `measure_entry_error(path: &Path, error: io::Error) -> io::Error`, which keeps the error's kind and gives that text. No type changes, and folders words it as before, so its FolderError names the folder and, through this text, the entry inside it. A contract case holds it: an entry below `path` that cannot be read (a folder whose listing is refused) answers that kind, with its own path at the start of the text. A `path` not found at all is zero bytes and no time, as today. So is a `path` whose facts were read but whose own listing then answers not found: it vanished between the two, as an entry gone mid-walk does. The real file system cannot be made to lose an entry at that instant, so no contract case holds this. system-memory's own test covers it with its vanish hook (below). Both file systems add each entry by wuji-types' pure `measure_entry(size: TreeSize, kind: FsEntryKind, len, mtime: Option<u64>) -> TreeSize`: a folder adds no bytes, a file, a link or any other entry adds `len` (saturating), and the entry's time, when it has one, counts toward newest |
  | `free_bytes(path) -> io::Result<u64>` | the bytes the caller may still write on that path's volume: statvfs_free_bytes on Unix, free_bytes_available_to_caller on Windows. A path holding a NUL answers InvalidInput, as std does |
  | `volume_of(path) -> io::Result<u64>` | folders' volume_of, per platform as today |
  | `realpath_forgiving(path) -> PathBuf` | wuji-types' realpath_forgiving with this file system's canonicalize: std's in wuji-system; in system-memory, its tree's, which resolves each link and `..` in the prefix that exists and answers NotFound past it. It never fails |
  | `write_whole_executable(path, bytes) -> io::Result<()>` (wave 4) | write_whole, the file executable from the moment it appears: on Unix the temp file gets mode 0o755 through its open handle before the rename, as land's guard sets its hooks today (HOOK_MODE); elsewhere as write_whole, since git for Windows runs a hook with its own sh |
  | `runnable(path) -> bool` (wave 4) | whether git would run the file: a regular file, or a link to one, with an exec bit on Unix, any such file elsewhere; nothing there, a broken link or a folder is false. It never fails, as land's chain_file_runnable today |
  | `write_link(path, target: &[u8]) -> io::Result<()>` (set fs-write-link, ADR 0147) | a symbolic link at `path` naming `target`, the link blob's bytes as git stores them, for git-memory's writers of a 120000 entry. A file or link already there is replaced. A folder there is refused as write_whole refuses one (IsADirectory), with nothing removed. Parent folders are made as write_whole makes them. On Unix the target is the bytes as given. On Windows the target must be UTF-8 (else InvalidData, nothing written), each `/` becomes `\`, and the link is a folder link when the target, read from the link's folder, is a folder now, else a file link, as git for Windows makes them. In system-memory a new link's time is 0 and a replaced node's time stays, as write_whole's are there ("Times and measure"). Its contract case: entry answers a link with that target, unfollowed; a file there is replaced; a folder there is refused and left as it was. The wuji-system rows also run on Windows and Linux (rule 18) |

- **`Runner`.** `run(program: &Path, argv: &[OsString], folder: &Path, limit: Duration) -> io::Result<ChildExit>`:
  run_formatter_child's call and answer. The program runs in `folder` with its output captured, in its own process
  group (a job object on Windows), and is ended with all it started when `limit` passes.
- **What moves and what stays.** A function that is all side effect (a read, a write, a clone, a measure, a run)
  becomes one of these methods, its answer moved to wuji-types. A function that mixes a decision with an effect keeps
  the decision in its crate and calls the method for the effect: the folder record's text, the need log's lines,
  the join state's JSON, a resolution's name, the presence walk's verdicts, the formatter's verdict on its answer.
  So folders, snapshot and join hold no `std::fs`, `std::process`, clock, `libc` or `windows-sys` call after wave 3.
  land follows in wave 4 by the same rule: the guard's config and hooks (written whole, a hook through
  write_whole_executable, a chain hook judged by runnable), the landing state, the zone replay state and the
  evidence rule go through FileSystem, and the bisect probe through Runner.

## oplog-memory: the op log's stand-in (wave 3)

- **`LogMemory<'a, G: ?Sized + GitRefs + GitHistory>`**, made over the git it moves refs in (`&'a G`, in practice a
  git-memory), bound as `oplog::Log` is by the traits it calls, so it needs no GitFolder. It implements LogOps in
  memory, and makes oplog's decisions by calling the same pure functions the real one calls (check_ref_moves,
  check_ref_names, check_protected_moves, decide_recovery, recovery_outcome), which move to wuji-types for it (house
  rule 1). `recover_fold`, the one fold over the open intents that recover and recover_kind both run (over
  GitRefs), lives in wuji-types too, so oplog and LogMemory call one copy; it is a move of oplog's two copies, with
  no new behaviour (Kong via gitio #26483):
  - **apply.** It refuses a bad move and a bad ref name with the real one's checks, in the real one's order, before
    anything is recorded. It checks each move's old value with read_ref and moves the refs with update_refs, all or
    none, and records the op. A key already done answers Repeated with its record. A move whose old value does not hold
    moves nothing and answers ApplyOutcome::Failed with OpResult::Stale, as oplog's apply does. It takes
    LockName::Oplog as the real one does, so an Oplog lock a test holds answers OplogError::Lock(LockError::Held).
  - **Protected.** A protected ref moved anywhere but forward (merge_base) is refused as oplog refuses it, judged
    after Repeated, as oplog judges it: both call check_protected_moves, which reads each protected ref and its merge
    base through the closures it is given and judges each move by protected_move_verdict.
  - **Values** are kept with their record and read back by read_valued_log.
  - **Locks.** A lock is held under its own file name, from wuji-types' lock_file_name, so a bad zone or folder id is
    the real one's BadName. Taking a free one runs the work and frees it after. Taking a held one answers
    HeldLockError naming the holder at once, whatever the wait: a stand-in never waits. Its LockError::Held `path` is
    lock_file_name's answer as a relative path (`land.lock`, `join-<zone>.lock`), since the stand-in has no common
    folder; the real one gives `<common>/wuji/locks/<file>`, so the contract suite never compares `path` across the
    two. The notifier is called once with the holder only where the real one would start a wait, that is where
    lock_wait_bound gives a bound above zero (SPEC-oplog WO-oplog-3: Oplog's 10 seconds): always for Oplog, for a
    queued name only when `wait` is above zero. For a queued name with a wait of zero, and for Land and Rename, the
    real one refuses at once without notifying, so it is not called.
  - **recover** decides each open intent as the real one does (decide_recovery, then recovery_outcome for the phase
    and result it closes with): none open answers none; a
    half-moved intent answers Mixed and stays open, as oplog leaves it, in a RecoverStopped whose `closed` holds the
    records of the intents it did close (wave 5, ADR 0149).
  - **Ids and time.** Op ids and change ids from a counter, each one new and well formed; unix_now from a clock the
    test sets, starting at 2026-01-01T00:00:00Z as Memory's does.
  - **Wave 4's methods.** with_lock takes the lock as the lock methods above do, without a wait. Remote intents
    are kept with their remote mark: open_remote_intent answers AlreadyOpen or Repeated as wuji-types'
    remote_intent_verdict decides, and otherwise checks the ref names as apply does and answers Opened with the new
    marked intent. close_intent appends the record wuji-types' close_intent_record makes (Done, or Failed with its
    refs) and answers it.
    read_marked_log answers every record with its mark and values, in order. host_name answers the name the test
    set, `memory` by default.
  - **Wave 5's methods (ADR 0147).** undo and restore take the twins' steps in the twins' order over its records
    without a remote mark, calling the pure steps wuji-types holds (above): a done key answers Repeated; then
    find_undo_target, or for restore the ref-name check; each current value read through its git; the plan; the
    evidence refusal; caller_op with an op id from its counter and its clock's time; then the protected apply as
    above. check_restore_ref_names and read_ref_value have no twin: oplog's Log calls them over its git, and
    LogMemory makes the same calls over its own (name_moves and check_ref_names with the git's
    check_ref_format; read_ref, its error OplogError::Git). move_old_refs is refused FolderNotMoved when the test
    set an old folder, and otherwise moves the old refs its git holds as the twin does. lock_path answers
    lock_file_name's answer as a relative path, as its Held `path` is (above), and BadName as the real one does,
    so the contract suite compares the file name and BadName, never the folder. clear_dead_locks clears the held
    locks whose holder its probe stand-in calls dead, judged as the twin judges.
- **What a test can set.** A lock held by a named holder; an open intent; the clock; the host name; the old store
  folder (wave 5); a pid's state (`set_pid_state(pid, PidState)`); one failure of a named method with a given
  OplogError. None of these is part of the contract suite.
- **The pids it starts with** (ADR 0148). Its probe answers as Memory's does, as a real system does: its own pid,
  the one its held locks name (1), is alive, and any pid the test did not set is Dead. A test that holds a lock for a
  live holder sets that holder's pid alive.
- **Dependencies:** wuji-api and wuji-types.

## wuji-system (implementation): the file system and processes (wave 3)

- **`System`** implements FileSystem and Runner over the real system. It holds the code moved out of folders and
  snapshot with its behaviour unchanged: the build-output clone (clone_build_dirs, copy_tree and their
  file-descriptor walk), the tree measure, the free-space and volume reads per platform, and the formatter's child
  with its process group and, on Windows, its job object (run_formatter_child and the job and kill helpers).
- **Dependencies:** wuji-api, wuji-types, and libc on Unix, windows-sys on Windows. folders and snapshot drop both.

## system-memory (implementation): the file system's and the runner's stand-in (wave 3)

- **`Memory`** implements FileSystem and Runner in memory.
  - **Files.** A tree of folders, files with their bytes, and links with their targets. write_whole and append_line
    behave as the real ones do, torn tail included. clone_tree copies the tree.
  - **Executable files (wave 4).** Each file carries an executable mark: write_whole_executable sets it, write_whole
    clears it (the real one renames a new temp file over the old), append_line keeps what the file had and leaves
    a new file clear, and a rename keeps it. runnable answers as the real one does on
    the platform the test runs on: on Unix a file, or a link to one, with the mark; elsewhere any such file.
    git-memory's own FileSystem (its folders' files) answers the two methods the same way.
  - **Times and measure.** Every node (file, folder or link) carries a modified time in unix seconds, 0 when new.
    A test sets one with `Memory::set_mtime(path, secs)`, which follows a link to its target and sets the target's
    time, as the real owner's set_mtime does (contract cases, below). A link's own time is set with
    `Memory::set_link_mtime(path, secs)`, which follows no link at its last part. Given a dangling link or a loop of
    links, set_mtime answers as it does for a missing path. measure_tree answers as the real one does: the bytes of
    every entry that is not a folder, a link counting as the length of its target's text and its target never
    read; and as newest, the newest modified time over every entry below the path (files, folders and links). A
    folder's own time is not counted when it is the path measured, so an empty folder's newest is None. A path that
    is a file or a link is measured as that one entry, its bytes and its own time, as the real one measures it.
  - **Volumes and space.** Every path is on one volume and has unlimited free bytes, unless the test sets a volume
    for a folder or the free bytes of a volume.
  - **The runner** runs nothing. A test sets each program's answer with `Memory::set_answer(program, Answer)`,
    `system_memory::Answer { Exited { code, stderr }, TimedOut { stderr }, Signal(i32) }`. `run` answers Exited as
    set, and TimedOut as ChildExit::TimedOut with the call's own `limit` and the stderr set, as wuji-system's runner
    gives the limit it was asked for. It answers Signal as `ChildExit::Exited { code: None, stderr: [] }`, as the
    real run answers a child a signal ended, whose exit has no code. `run_attached` answers Exited as
    `ChildEnd::Code(code)`, or NoCode when the code set is None, and Signal as `ChildEnd::Signal`. It answers
    TimedOut as an io error of kind TimedOut. The real run_attached has no limit, so that answer only lets a test
    reach the io error arm, and no contract case uses it. A program with no answer set answers NotFound. Every call
    is recorded.
- **What a test can set.** Any file, folder or link; a volume per folder; free bytes per volume; the runner's
  answers; one failure of a named method with a given io error kind and raw OS code; a path another process removes
  just before the next remove_file of it, so that call finds it gone and answers false (a file that vanishes
  between list and remove); and a path another process removes just after measure_tree's walk lists it, so the walk
  finds it gone when it reads it and skips it (Orc #19226). Two marks by path (ADR 0184): `fail_entry_at(path,
  kind)`, after which entry of that path answers an io error of that kind every time, while its listing and its
  children answer as before; and `refuse_listing(path)`, after which the folder behaves as a mode-000 folder does
  on macOS, on every OS (house rule 6; Orc #29072, #29276, #29318, rlxrnvrr#2). entry still answers it as a
  folder. Each refusal is PermissionDenied with nothing changed, the mark kept:
  - being listed, measured or removed whole: list, measure_tree and remove_tree of the folder, and remove_tree of
    a folder holding it below (folders #29008);
  - renames across parents of the folder itself, over it (empty or not), into it and out of it;
  - anything made inside it: a file written or appended, write_new, a link, and a folder (create_dir, and
    create_dir_all of a new path under it);
  - removals inside it: remove_file, remove_dir and remove_tree of a child;
  - a clone from it: clone_tree answers Refused (its why starting `clonefile refused:`), nothing copied.

  The refusal comes before the answer the path would otherwise give (NotFound, AlreadyExists, DirectoryNotEmpty):
  the nearest node that exists at or above the path decides, and only a marked folder refuses. Ok as before: a
  rename of the folder within its parent (the mark moves with it, as it does under a renamed parent), remove_dir
  of the marked folder when it is empty, and create_dir_all of the marked folder itself. A test can read the tree
  back and the runner's calls. None of these is part of a contract suite; the contract owner's
  make_unreadable calls refuse_listing.
- **Dependencies:** wuji-api and wuji-types.

## wuji-api (interface): join and snapshot for land (wave 4, ADR 0132)

land reaches join only through `JoinOps` and snapshot only through `SnapshotOps`. As with LogOps, one value is bound
to one repository: the implementation holds the git handle and the FileSystem, so no method takes either. Both
traits are object safe. Each holds only what land calls ("no caller, no method"); cli, the program, keeps calling
join and snapshot directly until its own wave.

| JoinOps method | Answers as join's |
|---|---|
| `replay_mapped(base, tip: &str, onto, receipts) -> Result<Settled<MappedReplay>, JoinError>` | replay_mapped_settling |
| `replay_mapped_by_id(base, tip: &Oid, onto, receipts) -> Result<Settled<MappedReplay>, JoinError>` | replay_mapped_by_id_settling |
| `replay_mapped_continued(onto, commit, resolved, replayed_tip, remaining, receipts) -> Result<Settled<MappedReplay>, JoinError>` | replay_mapped_continued_settling |
| `resolved_commit_of(commit, replayed_tip, resolved_tree) -> Result<Oid, JoinError>` | resolved_commit_of |
| `continue_line(commit, remaining, tip) -> Result<ContinueLine, JoinError>` | continue_line (ADR 0155) |
| `replay_range_start_with_origin(zone_tip, origin_tip, request_tip, base) -> Result<Option<Oid>, GitError>` | replay_range_start_with_origin |
| `settle_receipts(onto, outcome, receipts) -> Result<Settled<MergeTreeOutcome>, JoinError>` | settle_receipts |
| `read_marked_files(folder, files) -> Result<Vec<MarkedFile>, JoinRunError>` | read_marked_files |
| `write_conflicted_files(folder, tree, files) -> Result<(Vec<PathBuf>, Vec<PathBuf>, Vec<PathBuf>), JoinRunError>` | write_conflicted_files |

| SnapshotOps method | Answers as snapshot's |
|---|---|
| `commit_paths(parent, paths, message) -> Result<CommitPathsOutcome, CommitPathsFailure>` | commit_paths |

- **The methods are the functions'.** Each has the arguments and answer of the function named, in the function's
  own shapes (`&Receipts`, `Option<&Oid>` for origin_tip and base, `Vec<PathBuf>` for files, `&[Oid]` for
  remaining), without `git` and `fs`. The `_settling` in a name goes, since every form now settles.
- **The real ones.** `join::Join<'a, G: ?Sized>`, made by `Join::new(git: &'a G, fs: &'a dyn FileSystem)`, with `G`
  bound by the git traits the functions need (GitRepo, GitRefs, GitObjects, GitHistory, GitFolder).
  `snapshot::Snapshot<'a, G: ?Sized>`, made by `Snapshot::new(git: &'a G, fs: &'a dyn FileSystem)`, with `G` bound
  by GitRepo, GitFolder and GitObjects. Each method is one call of its function. Each lives in the logic it calls.
- **Not in a trait.** snapshot's run_in_group: land's bisect calls `runner.run` and wuji-types'
  decide_group_run_end (above), so a SnapshotOps method would hold one line. oplog's read_wuji_trailers: land calls
  GitObjects' `trailers` and wuji-types' pick_wuji_trailers, as wave 3's callers do (ADR 0122).
- **The stand-ins:** `join_memory::JoinMemory` and `snapshot_memory::SnapshotMemory` (below).

## join-memory and snapshot-memory: join's and snapshot's stand-ins (wave 4, ADR 0132)

- **`JoinMemory<'a, G: ?Sized + GitRefs>`**, made over the git it reads (`&'a G`, in practice a git-memory). It
  implements JoinOps in memory. It replays
  nothing, writes no object and moves no ref: join's replay is proven by join's own tests and the join_ops suite,
  and land's tests prove what land does with join's answers.
  - **The shapes the suite pins, it answers itself,** by the checks and pure functions join uses. A replay method
    checks onto first: an onto the git lacks is JoinError::OntoMissing. Then a tip the git lacks is TipMissing,
    read by its ref for replay_mapped and by its id for replay_mapped_by_id. Both checks are wuji-types' pure
    `onto_found(found: Option<Oid>, onto: &Oid) -> Result<(), JoinError>` and `tip_found(found: Option<Oid>, tip:
    &str) -> Result<Oid, JoinError>`, moved from join (house rule 1): join and JoinMemory each ask their git
    (rev_parse for onto and an id, read_ref for a ref) and pass the answer to them, so neither holds a copy. A range whose base is its tip is
    Clean(onto), with no mapped commits and nothing settled. settle_receipts of a Clean outcome answers it as
    given, with nothing settled.
  - **Everything else, it answers from what the test set** for that method: the answers to give, in the order
    set. continue_line is wholly so, since its walk needs GitHistory and the rule stays in join. read_marked_files
    and write_conflicted_files are wholly so too: join's file loop needs the FileSystem
    trait, so it can move neither to wuji-types nor, being logic, to wuji-api, and a copy in join-memory would
    break house rule 1. The marker rule stays in join. A call with no answer left panics, naming the method: a
    land test that reaches join's work without saying what join answers has not chosen its case.
  - **It records every call** with its arguments, receipts excepted, for the test to read back.
- **`SnapshotMemory`**, made by `SnapshotMemory::new()`: what it answers itself needs no git and no file. It
  implements SnapshotOps in memory, makes no commit and writes no file.
  - **Itself:** a named path that is absolute, or has a `..` part, is refused before anything is read, by
    wuji-types' outside_path (moved from snapshot for it, house rule 1). No named paths answer Same.
  - **Everything else** from what the test set, a call with none left panicking; every call recorded, as
    JoinMemory's.
- **What a test can set.** The answers, per method. None of these is part of a contract suite.
- **Zones.** join-memory is in the join zone and snapshot-memory in the snapshot zone. Each new crate needs its
  manifest line (creator) and its jin.toml zone paths (orc), as wave 3's did.
- **Dependencies:** wuji-api and wuji-types.

## wuji-api (interface): folders and land, and the traits' growth, for verbs (wave 5, ADR 0142)

verbs (SPEC-cli "Wave 5") reaches folders only through `FoldersOps` and land only through `LandOps`, and join,
snapshot, the op log, the disk and other programs through JoinOps, SnapshotOps, LogOps, FileSystem and Runner, each
grown by what verbs calls.
- **One method per function verbs calls.** Each new method has the arguments and answer of the function it calls,
  in the function's own shapes, without the handles the implementation holds. Each is named as the function is,
  less `_settling`, as in wave 4; `_waiting` stays. A method whose work or step is a closure is `where Self:
  Sized`; the rest are object safe, a `&dyn Fn` argument (a receipts check, a LockWait's notify) included. Nothing
  else is a method ("no caller, no method").
- **The tables** (below) are the functions the set's survey found (SPEC-cli "Wave 5", "The method lists come from a
  survey"), on develop 26c05c0c0 with each lane's drop-reexports member: for each of folders, land, join, snapshot
  and oplog, the public functions that cli's code calls outside its tests. A function that only tests call gets no
  method. A pure function gets none either: it moves to wuji-types (above). A function the program calls to build
  a handle stays a function (the next two items). `Join::new`, `Snapshot::new`, `Folders::new`, `Land::new` and
  `Log::new` are the program's.
- **Bound to one repository.** As LogOps and JoinOps are, so no method takes a git, a log, a FileSystem or a Runner.
  - The real ones live in the logic they call.
  - `folders::Folders<'a, G: ?Sized, L>` is made by `Folders::new(git: &'a G, log: &'a L, fs: &'a dyn
    FileSystem)`. folders takes no Runner (SPEC-folders "Wave 3").
  - `land::Land<'a, G: ?Sized, L, G2: ?Sized, L2, J: ?Sized, S: ?Sized>` is made by `Land::new(git, log, origin:
    Option<(&'a G2, &'a L2)>, join: &'a J, snapshot: &'a S, fs, runner)`. Its publish and hotfix methods use the
    origin it holds.
  - `join::Join` is made by `Join::new(git, log, fs)` and `snapshot::Snapshot` by `Snapshot::new(git, log, fs,
    runner)` from wave 5, since save and the snapshot take a log and the formatted snapshot a Runner.
  - Each is bound by the traits its functions need, and each method is one call of its function. The existing
    `Join`, `Snapshot` and `Log` gain one method per new function in the same way.
- **The guarded origin is found before Land is made.** land's `local_origin` and `origin_guarded` stay public
  functions that the program calls (SPEC-land "Wave 4"), not methods: the program needs their answer to build the
  handles that Land is made with.
- **The op log's folder is moved before the Log is made.** oplog-files' move_store_folder moves the store's folder
  under its new name, so it runs before there is a Log over it. The program runs it before it builds the Log, as
  it finds the guarded origin before it makes Land. verbs then runs the rename's other steps, LogOps'
  move_old_refs and LandOps' rewrite_old_guard_hooks, so the rename keeps its order: folders, then refs (SPEC-oplog
  "The rename's move"). The time verbs needs comes from LogOps' unix_now, so verbs calls no oplog-files function.
- **An unused argument goes.** join's release_partners_settling never reads its `zone`, and folders'
  force_remove_set_aside never reads its `_saved`. From wave 5 neither the method nor the function takes it, since
  the function's one caller outside its tests changes in the set.
- **The make methods take the setup's values.** folders' make forms take a FolderSetup, which holds the git and the
  FileSystem. Their methods take its other parts, `path, floor_bytes, sweep, actor`, before the function's own
  arguments, and build the FolderSetup from them and the handles (SPEC-folders "Wave 5").
- **FileSystem and Runner grow only by a need.** A need of verbs that no method meets gets a method on the trait
  whose subject it is (SPEC-cli "Wave 5"), with platform code and no decision in it, as wave 4's
  write_whole_executable. Its system-memory form and contract case come with it.
- **The stand-ins** are `folders_memory::FoldersMemory` and `land_memory::LandMemory`, below. JoinMemory,
  SnapshotMemory, LogMemory and system-memory gain the new methods by their own rules: LogMemory and system-memory
  hold state and answer as the real ones do; JoinMemory and SnapshotMemory answer what the test set.
- **Still to come.** WO-land-15's release-line functions join LandOps' table by the same rule when that order
  joins, since verbs' add-release and releases call them (SPEC-cli 10).
- **FileSystem and Runner, from cli's own platform calls** (ADR 0144). cli's survey on its zone at develop
  26c05c0c0 found 103 calls into std::fs, std::process, std::env and the clock outside its tests, and none into
  libc or windows-sys. Each goes one of four ways:
  - **A method that exists.** The 56 a FileSystem, LogOps or Clock method already does, and the 12 reads as text:
    `read` and verbs' own UTF-8 step, answering InvalidData as std's read_to_string does. The savings log's line is
    `append_line`, which also syncs it.
  - **A new method,** in the table below (FileSystem 5, Runner 2), each with its system-memory form and contract
    case: the 10 file calls no method does, the 8 strict canonicalizes and the one single-level create, and the 10
    child processes other than the exit.
  - **A handle the program passes.** The time cli reads directly and the process id go through wave 2's `Clock`
    and `ThisProcess`, which verbs takes as it takes its other handles. A verb in a repository reads the time
    through LogOps' unix_now instead, as disk and sweep do today.
  - **The program's** (SPEC-cli "Wave 5"): the working folder, the temp folder, this binary's path, the
    environment, stdin, the terminal and the exit.

| FileSystem method (wave 5) | What it does |
|---|---|
| `write_new(path, bytes, mode: Option<u32>) -> io::Result<()>` | a file that must not exist yet: created exclusively (AlreadyExists when anything is at `path`), `bytes` written through the open handle, and on Unix `mode` set through that handle, the umask's default when None; elsewhere `mode` is ignored. install's temp files today |
| `write_whole_synced(path, bytes) -> io::Result<()>` | write_whole with the temp file's data synced to disk before the rename, as the config's write does today |
| `create_dir(path) -> io::Result<()>` | one folder level, as std's create_dir: AlreadyExists when something is there, NotFound when the parent is missing, so install names the level that failed |
| `remove_dir(path) -> io::Result<()>` | one empty folder, as std's remove_dir: an error when it holds anything or is not there |
| `canonicalize(path) -> io::Result<PathBuf>` | std's canonicalize: every link and `..` resolved, NotFound when any part is missing. system-memory walks its tree as for realpath_forgiving and answers NotFound past the prefix that exists |

| Runner method (wave 5) | What it does |
|---|---|
| `start_detached(program, argv, folder) -> io::Result<()>` | starts `program` in `folder`, no shell, with stdin, stdout and stderr null, in a process group of its own (on Windows detached, in a new process group), and leaves it: never waited for or read. mootx01's start today |
| `run_attached(program, argv, folder, input: Option<&[u8]>) -> io::Result<ChildEnd>` | runs `program` in `folder` with no limit, its stdout and stderr the process's own. With `input`, its stdin is a pipe given those bytes and then closed, and a child that exits without reading them is no error; without, it reads the process's stdin. `ChildEnd { Code(i32), Signal(i32), NoCode }`, in wuji-types: the exit code, the signal that ended it (Unix only), or neither. The repository's own hook that the guard chains to, today |

The contract cases: write_new refuses a path that is there and writes one that is not; write_whole_synced answers
as write_whole does; create_dir and remove_dir each refuse their error case and do their one level; canonicalize
answers NotFound for a missing part and resolves a link; start_detached returns before a program that sleeps
ends; run_attached passes its input through and gives the code, and on Unix a signal.

| JoinOps method (wave 5) | Answers as join's |
|---|---|
| `absorb(zone, request_ref, base, tree, paths, actor) -> Result<AbsorbAnswer, JoinRunError>` | absorb |
| `absorb_checkout(parent_ref, branch_ref, base, tree, paths, actor) -> Result<AbsorbAnswer, JoinRunError>` (SPEC-checkouts "absorb") | absorb_checkout |
| `check_restore_join_state(folder, op) -> Result<(), JoinRunError>` | check_restore_join_state |
| `join_on_base_with_origin(folder, zone, request_ref, base, origin_tip, names, actor, receipts) -> Result<Settled<BaseJoinWith>, JoinRunError>` | join_on_base_with_origin_settling |
| `join_checkout(folder, parent_ref, branch_ref, base, actor, receipts) -> Result<Settled<BaseJoinAnswer>, JoinRunError>` (ADR 0165) | join_checkout_settling |
| `make_partner_merge(zone_tip, partners, receipts) -> Result<Settled<PartnerMerge>, JoinError>` | make_partner_merge_settling |
| `overlap(requests) -> Result<Vec<OverlapPair>, JoinError>` | overlap |
| `overlap_for(requests, name) -> Result<Vec<OverlapPair>, JoinError>` | overlap_for |
| `cut_partner_side(name, pin) -> Result<Option<PartnerSide>, JoinRunError>` | cut_partner_side |
| `partner_side(partner, joining) -> Result<PartnerSide, JoinRunError>` | partner_side |
| `paused_join(git_dir) -> Result<Option<PausedJoin>, JoinRunError>` | paused_join |
| `put_back_resolutions(op) -> Result<ResolutionsPutBack, JoinRunError>` | put_back_resolutions |
| `release_partners(request_ref, base, actor, receipts) -> Result<Settled<ReleaseAnswer>, JoinRunError>` | release_partners_settling, without its unused `zone` |
| `resolve_on_base(folder, tree, actor, receipts) -> Result<Settled<(JoinAnswer, Option<ResolvedBase>)>, JoinRunError>` | resolve_on_base_settling |
| `restore_join_state(folder, op) -> Result<RestoredJoin, JoinRunError>` | restore_join_state |

| SnapshotOps method (wave 5) | Answers as snapshot's |
|---|---|
| `save(target, sentence, extra_folders, size_cap, rule) -> Result<SaveOutcome, SaveError>` | save |
| `save_from_snapshot(target, sentence, built_on, snap, rule) -> Result<SavedWithSnapshot, SaveError>` | save_from_snapshot |
| `snapshot_folder(target, extra_folders, size_cap) -> Result<SnapshotOutcome, SnapshotError>` | snapshot_folder |
| `snapshot_folder_formatted(target, extra_folders, size_cap, formatter) -> Result<SnapshotOutcome, SnapshotError>` | snapshot_folder_formatted |
| `folder_saved_state(target, extra_folders, size_cap) -> Result<SavedState, SnapshotError>` | folder_saved_state |
| `saved_paths(head_tree, tree) -> Result<Vec<SavedPath>, SnapshotError>` | saved_paths |

cli also calls wave 4's `commit_paths`. snapshot's run_in_group stays out of the trait (wave 4).

| LogOps method (wave 5) | Answers as oplog's, over the Log's store |
|---|---|
| `undo(scope, caller, protected) -> Result<ApplyOutcome, OplogError>` | undo_in |
| `restore(op_id, refs, caller, protected) -> Result<ApplyOutcome, OplogError>` | restore_in |
| `check_restore_ref_names(refs) -> Result<(), OplogError>` | wuji-api's free check_restore_ref_names over the Log's git (it has no twin; "Three free functions", above) |
| `read_ref_value(refname) -> Result<Option<Oid>, OplogError>` | wuji-api's free read_ref_value over the Log's git (it has no twin; "Three free functions", above) |
| `move_old_refs(actor) -> Result<Option<ApplyOutcome>, RenameError>` | move_old_refs_in, with the store's PidProbe and the store's `old_folder_left` (ADR 0147) |
| `lock_path(name) -> Result<PathBuf, LockError>` | lock_path_in, the store's lock file for `name` (for messages) |
| `clear_dead_locks(held) -> Result<Vec<String>, LockError>` | clear_dead_locks, with the store's PidProbe |

cli's other oplog calls are wave 3's and wave 4's methods already: read_op_log, read_valued_log, read_marked_log,
open_intent, recover, with_lock, with_lock_notifying, new_op_id and apply_protected. Their path forms go
(SPEC-oplog "Wave 5").

| FoldersOps method | Answers as folders' |
|---|---|
| `attempts_left(zone, request) -> Result<Vec<String>, FolderError>` | attempts_left |
| `clone_build_dirs(parent, folder, build_dirs) -> Vec<BuildDirClone>` | clone_build_dirs |
| `disk(now, idle_days, zones, extra_refs, protected) -> Result<DiskReport, FolderError>` | disk |
| `drop_attempts_set_aside(zone, request, saved, actor, wait) -> Result<(Vec<u32>, Vec<SetAside>), FolderError>` | drop_attempts_set_aside |
| `drop_request_set_aside(folder, saved, refused, cap, receipts, actor, wait) -> Result<(Dropped, Vec<SetAside>), FolderError>` | drop_request_set_aside |
| `finish_set_aside(set_aside) -> Vec<SetAsideLeft>` | finish_set_aside |
| `folder_presence(worktree) -> Result<Presence, FolderError>` | folder_presence (no git argument, SPEC-folders WO-folders-8 "Three answers") |
| `folder_unsaved(folder, volume) -> Result<UnsavedOrSkipped, FolderError>` | folder_unsaved |
| `force_remove_set_aside(folder, actor, wait) -> Result<(Dropped, Vec<SetAside>), FolderError>` | force_remove_set_aside, without its unused `_saved` |
| `keep_set_aside(zone, request, k, saved, actor, wait) -> Result<(Oid, Oid, Vec<SetAside>), FolderError>` | keep_set_aside |
| `make_attempts_waiting(path, floor_bytes, sweep, actor, zone, request, paths, n, wait) -> Result<Vec<FolderRecord>, AttemptsStopped>` | make_attempts_waiting |
| `make_request_folder_on_waiting(path, floor_bytes, sweep, actor, zone, request, paths, base, wait) -> Result<FolderRecord, FolderError>` | make_request_folder_on_waiting |
| `make_request_folder_waiting(path, floor_bytes, sweep, actor, zone, request, paths, wait) -> Result<FolderRecord, FolderError>` | make_request_folder_waiting |
| `make_zone_folder_waiting(path, floor_bytes, sweep, actor, zone, paths, start, wait) -> Result<FolderRecord, FolderError>` | make_zone_folder_waiting |
| `make_checkout_folder_waiting(path, floor_bytes, sweep, actor, parent, branch, paths, start, wait) -> Result<CheckoutRecord, FolderError>` (ADR 0165) | make_checkout_folder_waiting: make_request_folder_on_waiting's steps with the branch and start given (SPEC-checkouts) |
| `read_checkout_record(git_dir) -> Result<Option<CheckoutRecord>, FolderError>` (ADR 0163) | read_checkout_record |
| `rewrite_checkout_base(folder, base) -> Result<CheckoutRecord, FolderError>` (ADR 0165) | rewrite_checkout_base, as rewrite_request_base for a checkout |
| `need_checkout_waiting(folder, paths, wait) -> Result<CheckoutRecord, FolderError>` (ADR 0167) | need_checkout_waiting: need in a checkout (SPEC-checkouts), the paths appended to the record's `paths` (`.` makes the cone whole), the record answered; no need line and no gap |
| `move_folder_with_receipts(folder, old, new, saved, actor, index_tree, receipts, wait) -> Result<(), FolderError>` | move_folder_with_receipts |
| `narrow_waiting(folder, paths, wait) -> Result<ConeSet, FolderError>` | narrow_waiting |
| `need_records() -> Result<NeedLog, FolderError>` | need_records |
| `need_waiting(folder, paths, actor, wait) -> Result<Needed, FolderError>` | need_waiting |
| `read_folder_record(git_dir) -> Result<Option<FolderRecord>, FolderError>` | read_folder_record |
| `read_recorded_base(git_dir) -> Result<Option<RecordedBase>, FolderError>` | read_recorded_base |
| `read_zone_merge(git_dir) -> Result<Option<RecordedBase>, FolderError>` | read_zone_merge |
| `remake_orphans(zone, request, actor, wait) -> Result<Vec<PathBuf>, RemakeStopped>` | remake_orphans |
| `remove_every_folder(actor, wait) -> Result<(Vec<(PathBuf, Removed)>, Vec<SetAside>), FolderError>` | remove_every_folder |
| `remove_set_aside(folder, saved, refused, cap, receipts, origin, actor, wait) -> Result<(Removed, Vec<SetAside>), FolderError>` | remove_set_aside |
| `restart_zone_waiting(request, wait) -> Result<Restarted, FolderError>` | restart_zone_waiting |
| `rewrite_request_base(folder, base) -> Result<FolderRecord, FolderError>` | rewrite_request_base |
| `set_zone_merge(folder, merge) -> Result<(), FolderError>` | set_zone_merge |
| `set_zone_paths_waiting(folder, paths, target: Option<&Oid>, wait) -> Result<FolderRecord, FolderError>` | set_zone_paths_waiting, with the optional target SPEC-folders' "What goes to git's cone" gives it: the commit whose tree judges the cone's paths, cli's refresh onto a partner merge passing the merge; None judges by HEAD's tree. The function takes the same argument |
| `sweep_build(now, idle_days) -> Result<SweepBuildOutcome, FolderError>` | sweep_build |
| `sweep_refs(actor, zones, extra_refs, protected, wait) -> Result<SweptRefs, FolderError>` | sweep_refs |
| `sweep_set_aside() -> Result<SetAsideSwept, FolderError>` | sweep_set_aside |
| `uninit_folder_checks() -> Result<Vec<FolderLeft>, FolderError>` | uninit_folder_checks |
| `widen_waiting(folder, paths, wait) -> Result<ConeSet, FolderError>` | widen_waiting |

**FolderRecords: the folder record's four methods** (ADR 0185; Orc #29256, cli #29245). wuji-api holds a second,
narrow trait beside FoldersOps, `FolderRecords`, with the four methods that read and rewrite a folder's record:
`read_recorded_base`, `read_checkout_record`, `rewrite_request_base` and `rewrite_checkout_base`, each with
FoldersOps' signature and answer (the table above). read_recorded_base answers the recorded base of any folder
record, a zone's and an attempt's as well as a request's, with the partners it records (Orc #29408, gitio
ouoxwtqx). FoldersOps keeps them too. wuji-api gives every FoldersOps a
FolderRecords by a blanket impl (`impl<T: FoldersOps + ?Sized> FolderRecords for T`), each method calling the
FoldersOps one, so folders' Folders and FoldersMemory implement nothing new. Code that reaches the record and
nothing else of folders (verbs' shared record helpers: read_base_of, read_request_base and the record rewrite)
takes `FolderRecords`, never FoldersOps, so its stand-in has those four methods and no more (house rule 3).

| LandOps method | Answers as land's |
|---|---|
| `read_squash(commit) -> Result<Squash, SquashError>` | read_squash |
| `squash_with_commit_hooks(refs, zone, actor, message, receipts) -> Result<Settled<SquashAnswer>, HookedCommitSquashError>` | squash_with_commit_hooks_settling |
| `squash_part_with_commit_hooks(refs, zone, part, actor, message, receipts) -> Result<Settled<SquashPartAnswer>, SquashPartError>` | squash_part_with_commit_hooks_settling |
| `squash_request_with_commit_hooks(refs, zone, request, request_ref, base, actor, message, receipts) -> Result<Settled<SquashRequestAnswer>, SquashRequestError>` | squash_request_with_commit_hooks |
| `would_merge(refs, squash, receipts) -> Result<Settled<WouldMerge>, SquashError>` | would_merge_settling |
| `would_merge_with(refs, squash, with, receipts) -> Result<Settled<WouldMergeWith>, LandError>` | would_merge_with_settling |
| `land_batch_checked(refs, squash, actor, rule, receipts) -> Result<Settled<EvidenceChecked<BatchLandAnswer>>, LandError>` | land_batch_checked_settling |
| `land_batch_checked_with_resolution(refs, squash, resolution, actor, rule, receipts) -> Result<Settled<EvidenceChecked<ResolvedLandAnswer>>, LandError>` | land_batch_checked_with_resolution |
| `back_out_batch(refs, actor) -> Result<BatchBackOutAnswer, LandError>` | back_out_batch |
| `commit_files_with_commit_hooks(refs, paths, message, actor) -> Result<CommitFilesAnswer, HookedCommitFilesCommitError>` | commit_files_with_commit_hooks |
| `read_landing_batch() -> Result<Option<Vec<BatchMember>>, LandingStateError>` | read_landing_batch |
| `read_landing_requests() -> Result<Option<Vec<LandingRequest>>, LandingStateError>` | read_landing_requests |
| `read_landing_resolutions() -> Result<Option<Vec<(String, Oid)>>, LandingStateError>` | read_landing_resolutions |
| `publish_with_push_judged_recorded(refs, actor, push, catch_up, rule) -> Result<PublishJudged, PublishRecordedError>` | publish_with_push_judged_recorded |
| `publish_hotfix_recorded(refs, actor, push, catch_up, rule, hotfix_rule, hotfix) -> Result<HotfixJudged, PublishRecordedError>` | publish_hotfix_recorded |
| `after_publish_pausing(refs, published, others, actor, receipts) -> Result<(Vec<Settled<ZoneMove>>, Vec<ZoneReplayPause>), AfterPublishError>` | after_publish_pausing |
| `after_hotfix_pausing(refs, zones, actor, receipts) -> Result<(Vec<Settled<ZoneMove>>, Vec<ZoneReplayPause>), AfterPublishError>` | after_hotfix_pausing |
| `pause_zone_replay(folder, pause) -> Result<PathBuf, ZonePauseError>` | pause_zone_replay |
| `resolve_zone_replay(folder, tree, actor, receipts, open_requests) -> Result<Settled<ZoneResolved>, ZoneResolveError>` | resolve_zone_replay |
| `published_zone_squash(refs, zone) -> Result<Option<Oid>, AfterPublishError>` | published_zone_squash |
| `check_hooks_path() -> Result<(), HooksPathError>` | check_hooks_path |
| `check_chain(chain) -> Result<(), ChainError>` | check_chain |
| `read_guard_file() -> Result<Option<GuardFile>, GuardError>` | read_guard_file |
| `read_guard_chain() -> Result<Option<String>, GuardError>` | read_guard_chain |
| `guard_status() -> Result<GuardState, GuardError>` | guard_status |
| `guard_chain_status() -> Result<GuardChainState, GuardError>` | guard_chain_status |
| `guard_install_chained(refs, chain: Option<&str>, protected) -> Result<(), GuardError>` | guard_install_chained |
| `guard_uninstall() -> Result<GuardRemoved, GuardError>` | guard_uninstall |
| `read_guard_packs(hook, input, refs, protected) -> Result<Vec<RefFacts>, GitError>` | read_guard_packs |
| `rewrite_old_guard_hooks() -> Result<Vec<PathBuf>, GuardError>` | rewrite_old_guard_hooks |
| `record_evidence(name, commit, actor, detail, file) -> Result<RecordEvidenceAnswer, EvidenceError>` | record_evidence |
| `evidence_for(commit) -> Result<Vec<EvidenceEntry>, GitError>` | evidence_for |
| `missing_evidence(rule, stage, commits) -> Result<Vec<EvidenceGap>, GitError>` | missing_evidence |
| `bisect(probe_root, refs, last_pass, failed, test_command, timeout) -> Result<BisectReport, BisectError>` | bisect |
| `culprit_resolution(commit) -> Result<Option<Oid>, BisectError>` | culprit_resolution |
| `backup(refs, actor) -> Result<Backup, BackupError>` | backup |
| `restore_backup(refs, host, actor) -> Result<Vec<Restored>, BackupError>` | restore_backup |
| `push_branch(remote, plan: PushPlan, actor: &str) -> BranchPush` (ADR 0162) | push_branch |
| `promote(refs, protected, branch, commit, actor) -> Result<Promoted, PromoteError>` | promote |
| `answer_rereview(reviewed, new) -> Result<RereviewAnswer, RereviewError>` | answer_rereview |
| `withdraw(refs, zone, actor) -> Result<WithdrawAnswer, WithdrawError>` | withdraw |
| `withdraw_request(refs, zone, request, actor) -> Result<WithdrawAnswer, WithdrawError>` | withdraw_request |

land's after_publish_settling and back_out are called only by cli's tests, so they get no method.

## folders-memory and land-memory: folders' and land's stand-ins (wave 5, ADR 0142)

- **As JoinMemory is (wave 4).** Each implements its trait in memory. It moves no ref, writes no file and runs no
  process.
  - **The shapes the suite pins, it answers itself,** by the same pure functions folders and land use, moved to
    wuji-types where they are not there already (house rule 1). The set's preflights name those shapes: a
    refusal decided from the arguments alone, such as a bad name or a path outside the folder. Neither crate
    keeps a copy of a decision.
  - **Everything else, it answers from what the test set** for that method, in the order set. A call with no answer
    left panics, naming the method: a verbs test that reaches folders' or land's work without saying what it
    answers has not chosen its case.
  - **It records every call** with its arguments, closures and receipts excepted, for the test to read back.
- **What a test can set.** The answers, per method. None of these is part of a contract suite. The shape is
  JoinMemory's (ADR 0147): `set_answer(<Crate>MemoryAnswer::<Method>(answer))`, the enum holding one variant per
  trait method, each carrying that method's whole answer (`FoldersMemoryAnswer`, `LandMemoryAnswer`), queued per
  method in the order set; and `calls() -> Vec<<Crate>Call>`, one variant per method with its arguments
  (`FoldersCall`, `LandCall`).
- **Zones.** folders-memory is in the folders zone and land-memory in the land zone (ADR 0142). Each needs its
  manifest line (creator) and its jin.toml zone paths (orc).
- **Dependencies:** wuji-api and wuji-types.

## oplog-files (implementation): the op log's store on disk (wave 2)

- **What it holds.** Everything of oplog that touches the disk, a process, the clock or the random source, moved
  out of oplog with its behaviour unchanged (SPEC-oplog):
  - `LogFile`: OpLogFile over `oplog_path(common)`, `<git-common-dir>/wuji/oplog.jsonl`: O_APPEND, one write per record, the file then
    its folder synced (the file only on Windows); read_back reads from the end, as open_intent does (ADR 0068).
  - `LockFolder`: LockFiles over `<git-common-dir>/wuji/locks/`: publish is the create_new temp file and link(2);
    every spelling of the store names the same lock (ADR 0046).
  - `KillPidProbe`, with the system reads behind it (proc_pidinfo, sysctl, /proc, kill, tasklist, the System32
    program path) and their pure parsers.
  - `SystemProcess`: ThisProcess, the host name read as SPEC-oplog WO-oplog-3 says.
  - `SystemClock`: Clock over the system's clock and std's monotonic time; `unix_now() -> u64`, the whole seconds
    of unix_nanos.
  - `SystemEntropy`: Entropy through `getrandom`.
  - The rename's folder step, `move_store_folder` with move_old_files and their pure decisions (SPEC-oplog "The
    rename's move"): it renames folders and files and nothing else. With it, `old_folder_left(common) ->
    Option<PathBuf>`, the old store folder when it is there and the new one is not, which the refs step refuses on.
- **Files.** `oplog_files::Files::at(common: &Path) -> Files` owns one of each, and `store(&self) -> OplogStore<'_>`
  lends them to oplog's logic. From wave 5 Files::at also reads old_folder_left(common) once, and store() lends it
  as OplogStore's `old_folder_left` (ADR 0147). `Files::of_lock(lock_file: &Path) -> Files` is the same with its locks folder the
  lock file's own folder. Only oplog-files knows the store's layout.
- **Dependencies:** wuji-api, wuji-types, getrandom, and libc on Unix.

## oplog-memory (implementation): the op log store's stand-in (wave 2)

- **What it is.** `oplog_memory::Memory::new(common: &Path)` implements all six store traits in memory, and
  `store(&self) -> OplogStore<'_>`. `common` is used only for the paths its messages name.
- **State.** The log's bytes; the lock files by name, publish exclusive under one Mutex; a state per pid, a pid it
  holds no state for being Dead; its own pid (alive) and host name; a clock whose sleep advances both of its times by the time asked, never waiting; and
  entropy that gives different bytes on each fill. A fresh Memory's clock reads unix_nanos at 2026-01-01T00:00:00Z
  (1767225600 seconds) and monotonic at zero.
- **What a test can set.** The log's bytes (a torn tail or an unreadable line included) and a lock file's text; a
  pid's PidState; its own pid; its host name, or HostUnknown; the clock's times; the entropy's next bytes, or a
  failure; one failure of a named method with a given error. A test can read back the log's bytes and the lock
  files' names and text. None of these is part of a contract suite.
- **Dependencies:** wuji-api and wuji-types.

## gitio (implementation) in wave 1

- **gitio's Git implements the six traits.** Each impl method is the inherent method's body, or calls it. The
  inherent methods stay until the last caller has moved to the traits, in wave 5.
- **The `repo` field.** It stays public through the waves, since callers outside gitio read it and folders' tests
  build a Git with it. `GitRepo::repo` answers it, and the field becomes private in wave 5.
- **Wave 5 (ADR 0142).** cli, the last caller of the inherent methods, calls only the constructors, `Git::new` and
  `Git::with_merge_rules` (SPEC-gitio "merge rules"), and passes the Git on. Both stay public: they make and set up
  the implementation and are no git operation, so no trait mirrors them (ADR 0147).
  - Each inherent method that a trait method mirrors goes, and its body moves into the trait impl.
  - The field `repo` becomes private: a caller reads it through `GitRepo::repo`, and a test builds a Git with
    `Git::new`.
  - `Git::new` stays inherent, as the program's constructor. `system_version` stays private, as wave 1 left it.
  - gitio's own tests call through the traits, importing them.

## git-memory (implementation): the git stand-in

- **Which traits, and when.** It implements GitRepo, GitRefs, GitObjects, GitHistory and GitRemote in wave 1.
  GitFolder comes in wave 3, whose crates are its first users.
- **State.** All in memory: blobs, trees and commits by id; refs; a symbolic HEAD; the repository folders, given
  when the stand-in is made, which `repo`, `common_dir`, `git_dir` and `toplevel` answer; and its remotes.
  - `at` gives a handle on another folder that shares the objects and refs.
  - `toplevel` answers the top of the folder the handle is on, as gitio's does: the main folder's top for a handle
    there, and a linked folder's own top for a handle on it (ADR 0151). Answering the main top for every handle, as
    built at impl_git_repo.rs:24-26, drifts from gitio (house rule 6), and gitio's order brings it in line.
- **A folder that is not there** (SPEC-gitio, ADR 0179). Holding a FileSystem, git_dir refuses a folder that is not
  an existing directory there, the worktree root (the top or a linked worktree's folder) included, with
  `GitError::no_folder(folder)`, as gitio does. A missing folder outside every worktree gets the same refusal; an
  existing one gets git's `fatal: not a git repository`, code 128. Holding no FileSystem, it does not check a folder
  inside a worktree and answers its git dir. The contract case git_dir_of_a_missing_folder_is_no_folder runs on
  both (Orc #28185, gitio #28179).
- **A folder inside a worktree.** A query about a folder (head, toplevel, git_dir) given a subfolder of a worktree
  answers for the worktree that holds it, as real git does when run from a subfolder: it takes the registered
  worktree folder that is the nearest ancestor of the folder's real path. worktree_remove and worktree_fill keep the
  exact match, since git refuses `worktree remove` on a subfolder. Contract rows for both run on gitio and
  git-memory alike (Orc #28670, gitio pnkm#5).
- **Ids.** An id is 40 or 64 lowercase hex characters, a hash of the object's own bytes, so the same object always
  has the same id. It need not be git's id.
- **disk_usage_only.** The summed byte length of the stored objects reachable from `refs` and from no other ref.
  It refuses a ref name with gitio's two refusals, before reading anything, and answers Ok(0) for no refs. A ref it
  does not hold is a GitError naming it. The contract suite compares the two sides only where both answer alike
  (no refs, the refusals, an unknown ref, more than zero for a ref nothing else reaches), since git's answer is the
  on-disk, compressed upper bound.
- **rev_parse.** It takes only `HEAD`, a valid full ref (`refs/...`) or a full 40- or 64-hex id. Any other form
  (a short id, a branch name without `refs/`, a revision expression) is refused with a GitError, never answered
  None. A taken form that names no commit answers None.
- **Merges.** merge_tree and replay merge path by path:
  - a path only one side changed takes that side;
  - a path both sides changed to the same entry is clean;
  - a path both sides changed to different entries is conflicted.

  Git merges some such paths line by line. The contract suite holds no case where the two would answer
  differently. A logic test that needs a line-by-line merge is not a logic test.

  Merge rules (the configured TOML unions, SPEC-gitio) belong to `gitio::Git`, not to the GitHistory trait. The
  stand-in answers as a Git with empty rules does: a conflicted path stays conflicted.

  replay keeps SPEC-join's empty-commit rule (WO-join-1): a commit the replay empties is dropped, one empty at its
  source is kept, a range wholly dropped answers onto. A test can set it to keep the commits it empties, as git
  2.46.0's replay does, so join's count and fall-back (ADR 0015) is tested on it. Neither is a contract case, since
  real git's answer depends on its version.

  Which commits replay takes follows git 2.54.0:
  - **A root commit** (no parent) is replayed against an empty tree and passes through the same rule: one the
    replay empties is dropped, as git 2.54.0 drops it (exit 0, nothing written for it). Like the rule itself, that
    is not a contract case.
  - **A merge commit** (two or more parents) in the range is refused before anything is written. The answer is a
    GitError with exit code 128 and git's stderr `fatal: replaying merge commits is not supported yet!`. This is a
    contract case, run on gitio and git-memory alike.
- **Remotes.** A remote is another git-memory, registered by name, so fetch_ref, ls_remote and push_labelled move
  refs and objects between two stand-ins. The lease is judged as git's is. A remote name it does not know answers
  a GitError with code 128 whose stderr holds git's `Could not read from remote repository`, so
  GitError::is_unreachable reads it as it reads gitio's (SPEC-gitio "Reading a remote's failure").
- **What a test can set.**
  - It can make a named method fail once with a given GitError, so a logic test reaches its error paths.
  - It can read back every labelled write's OperationLabel.
  - It can set the git version `version` answers (`set_version`); a new stand-in answers `Version::FLOOR`.
  - It can mark a path in a folder ignored. git-memory reads no ignore file; the mark stands in for git's ignore
    rules. status_paths then leaves that path out, as git's status does. snapshot_tree_excluding leaves it out
    as it leaves out an Exclude, as gitio takes only the files git does not ignore (SPEC-gitio
    snapshot_tree_excluding). folder_move_with_receipts overwrites it when it is in the way, as git does (Folder
    moves, below). StatusPaths carries no ignored list.
  - It can be made bare (ADR 0150): worktree_list's first entry is then bare, git_dir in the store answers its
    common dir, and toplevel there fails as git's does in a bare store, a GitError with exit code 128 and git's
    `fatal: this operation must be run in a work tree`. A linked folder added to it answers its own top, as every
    handle does (State, above).
  - It can set a folder's HEAD to the all-zero id. It then answers as gitio does: worktree_list gives that folder's
    `head` as None, as gitio reads git's null id (SPEC-gitio worktree_list), and `head(folder)` fails as git does,
    a GitError with exit code 128 and git's `fatal: bad object HEAD`.
  - It can mark paths in a folder's index unmerged. status_paths then answers them in `conflicted`, index_tree
    answers `IndexTreeError::Unmerged` naming them, and folder_move_with_receipts fails with a GitError before it moves
    or takes in anything, as gitio answers git's failure on an unmerged index (SPEC-gitio).
  - It can plant a nested pin in a folder: `plant_nested_pin(folder, path, commit)` records a gitlink at `path`
    pinned at `commit`, and replaces any pin already at that path. nested_pins then answers that folder's pins in
    byte order of their paths, as gitio answers the gitlinks git lists.
  - None of these is part of the contract surface: no contract case calls one as the thing it tests. A GitFolder
    contract case may use the ignored, unmerged and nested-pin marks as its setup. Each side then reaches the same
    state its own way: on gitio, git really conflicts, reads a real ignore file and holds a real gitlink (planted
    with `update-index --cacheinfo 160000`); on git-memory, the marks. The case asserts only GitFolder's answers:
    status_paths' `conflicted`, index_tree's `Unmerged`, what is left out for an ignored path, and nested_pins'
    list (the case nested_pins_answers_a_pinned_folder).
- **Hooks and signing.** git-memory runs no hook and signs nothing. Their cases are gitio's own tests.
- **GitFolder (wave 3).** A folder's files live in a FileSystem the stand-in is given (`with_files(Arc<dyn
  FileSystem + Send + Sync>)`, in practice a system-memory), so a logic crate's file reads and the stand-in's folder
  writes see the same files. It is held by Arc, not borrowed, since the stand-in is Clone and kept in a map.
  `git_memory::new()` holds none; only a test that needs files gives one. git-memory does not depend on
  system-memory.
  - Only the folders' contents are in the FileSystem. The worktree records, each index, the sparse lists and each
    folder's HEAD are the stand-in's own state. status_paths walks the folder with list and entry.
  - **A link's target, read back** (ADR 0183). Every FileSystem reader (entry, the walks) gives a link's target in
    the platform's own form, as read_link gives it: on Windows with `\`, the turn write_link made. No FileSystem
    reader turns the form itself (Orc #29026, Coord-land #29022). Whoever reads a link as git does gives its target
    in git's form, as git for Windows reads every link back with `/` (its readlink turns each `\` into `/`):
    - git-memory reads a folder's links in its one walk of the folder, under status_paths, snapshot_tree_excluding
      and folder_move_plan. The walk gives each link's target in git's form: off Unix each `\` becomes `/`, and on
      Unix the bytes stand as read. So status_paths compares that with a 120000 entry's blob,
      snapshot_tree_excluding stores it as the link's blob, and folder_move_plan compares it with the blob in the
      way, each with `/` as gitio's answers on Windows (Orc #29102, gitio tlnqszzr).
    - land, comparing a target it reads through entry with a blob, turns it through wuji-types' path_text, the one
      shared conversion. The order is fixed (Orc #29055, land #29052): path_text of the target is compared with the
      blob first, and the target's raw bytes only when path_text fails (a target that is not UTF-8, on Unix).

    So a link written from an entry whose target holds `/` compares equal and is clean, as git's status answers;
    and on Windows an entry whose blob holds `\` (`a\b`) reads back as `a/b`, differs, and is changed, as git for
    Windows answers. The contract row for it runs on Windows too (rule 18).
  - **Worktrees.** worktree_add records a worktree and leaves its folder empty, as gitio's leaves it holding only
    `.git` (q64 make_empty_working_copy): sparse_set or worktree_fill fills it. worktree_list answers the records;
    worktree_remove drops the record and the folder; worktree_fill writes every file of HEAD's tree, whatever the
    sparse list, which stays as it is (q65 fill_working_copy).
  - **prunable.** worktree_list keeps every record and answers each one's `prunable` as gitio judges it, on whether
    the folder is there (SPEC-gitio worktree_list):
    - a recorded folder the FileSystem no longer holds is prunable: entry answers nothing, or answers an error
      (a parent that is now a file), as `Path::exists` answers false on an error. A link at the root counts as
      there, as gitio follows it (Coord-gitio #23192);
    - a folder added through a symlinked parent is recorded under its real path, so it is found there and is not
      prunable while it is there;
    - with no FileSystem (`git_memory::new()`) every record answers prunable false and nothing is refused: the
      stand-in cannot see the folders, so it never offers one as prunable.
  - **The index and status.** Each worktree has an index, a tree. index_tree and set_index read and set it;
    status_paths compares HEAD's tree, the index and the folder's files path by path; head and put_on_branch read
    and set its HEAD.
  - **Sparse paths** are a list per worktree: sparse_set, sparse_add, sparse_list, sparse_off and is_sparse keep it.
    - **The stored form** (ADR 0134). sparse_set and sparse_add store each path as git 2.54.0 stores it:
      - the ends trimmed of spaces and tabs, repeated `/` collapsed and a trailing `/` dropped;
      - `.` parts dropped and `..` parts resolved, and when the last part was `.` or `..`, a trailing `/` is kept
        (`a/.` is stored `a/`);
      - a path that resolves to the top is dropped, so a lone `.` stores nothing and lists `[]`;
      - a path under a listed one is dropped.
      sparse_add keeps the paths already stored as they are, and stores only the new ones this way.
    - **Refused, code 128, the list kept.** A path starting with `/` or `!`, or holding `*?[]`, is refused with git's
      `specify directories rather than patterns` text. Then a path that climbs above the top is refused with
      `fatal: could not normalize path <path>`.
    - **From a subfolder** ("A folder inside a worktree", above). sparse_set, sparse_add and write_blob_paths given
      a subfolder of a worktree take each path under that subfolder, as git does when run from it. A path starting
      with `/` is refused there instead, code 128, the list kept, with git's `fatal: '<path>' is outside repository
      at '<worktree>'`, not the patterns text (ADR 0183). A contract case holds it on gitio and git-memory alike.
    - **What the list covers.** sparse_set and sparse_add write the files the list covers, as q66 writes them, in
      cone mode:
      - every top-level file;
      - a file at or below a listed path without a trailing `/`;
      - a file directly in the folder of a listed path, or in any folder above one.
      So a stored `a/` covers only the files directly in `a`.
  - **Folder moves.** folder_move_with_receipts writes the new tree's files over the folder where the old tree's
    stand, and answers a file in the way as gitio does: a receipt file is taken (ADR 0089, ADR 0104), an untracked
    file equal to the incoming one is taken (ADR 0067), an ignored file in the way is overwritten, as git overwrites
    it (SPEC-gitio), and any other file in the way is refused. write_blob_paths
    and snapshot_tree_excluding read and write the folder's files.
  - The two takes, the empty folder worktree_add leaves and worktree_fill's whole tree under a sparse list are
    folder-suite cases, since both sides honour them.
  - **commit_with_hooks** commits as commit_tree does: no hook runs (above).
  - **maintenance** answers as for a repository with nothing to maintain. **nested_pins** answers the pins planted
    in that folder (plant_nested_pin, "What a test can set"), in byte order of their paths, and none when none was
    planted.

## The contract suites (wuji-api, feature `contract`)

- **One module per trait:** `contract::repo`, `refs`, `objects`, `history`, `remote` and `folder`.
- **Where the cases come from.** For each method, they are the answers its row in SPEC-gitio's tables names that
  both sides can give. For example, read_ref gives a value, an absent ref, and a name refused before git.
- **Who runs them.** gitio's `tests/contract.rs` and git-memory's `tests/contract.rs` each run every case through
  the one list in wuji-api, one `#[test]` per case.
  - gitio's runs make a throwaway repository per case, so they are a zit of the gitio zone.
  - git-memory's run in memory, so they are a zut.
- **The folder suite.** It runs against gitio from wave 1, and against git-memory from wave 3. Its factory also
  takes a way to write the folder's files, since its cases set up files the folder holds.
- **Same-id guards (ADR 0131).** ccwuji add-release guards a branch it found present by writing the id the branch
  already holds (SPEC-land 15). Two cases keep git-memory true to gitio on that:
  - refs: update_refs_labelled with a create (old absent) beside a guard of another ref `x -> x` commits both. The
    created ref holds its id, and the guarded ref still holds `x`. With the guarded ref moved to `y` first, the
    answer is the stale refusal, and neither ref moves.
  - remote: push_labelled with `atomic: true`, carrying a create (lease absent) beside a push of `x` leased at `x` to
    a ref on the remote that holds `x`, answers the create pushed and the guarded ref up to date. With the remote's
    ref moved to `y` first, both are refused, and the remote is unchanged: the guarded ref Refused(StaleLease), the
    create Refused(Other(`atomic push failed`)), the outcome SPEC-gitio's push_labelled row gives a ref git did not
    refuse for its own reason. The case asserts these outcomes whole.
  - These prove the stand-in, not ccvcslib's wrapper. ccvcslib's own tests prove that (its ADR 0101).
- **A write with nothing to move (ADR 0131).** A release-line run that writes no ref still records its op
  (SPEC-land 15):
  - refs: update_refs_labelled with no updates answers done and moves nothing, on gitio and git-memory alike;
  - log_ops: an apply with no moves logs the op, reads back Done, and moves no ref.
- **The store suites (wave 2):** `contract::op_log_file`, `lock_files`, `pid_probe`, `this_process`, `clock` and
  `entropy`. Their factory, `impl Fn() -> O` where `O: StoreOwner`, gives a fresh, empty owner; `pub trait
  StoreOwner { fn store(&self) -> OplogStore<'_>; }` sits in `wuji_api::contract` beside the cases, so a case may
  ask two traits of one store. oplog-memory's Memory and oplog-files' Files implement it; oplog-files' contract
  test uses an owner that holds its throwaway folder and a Files. The cases:
  - op_log_file: no log reads None and read_back visits none; appends read back in order, and newest first through
    read_back, which stops when visit answers false; an append after a torn tail starts on a line of its own, the
    torn line kept as it was. Since append writes only whole lines, op_log_file's factory also takes a way to write
    the log's raw bytes, `write_log: Fn(&O, &[u8])`, as the folder suite takes a file writer:
    `contract_cases!(op_log_file, factory, write_log)`.
  - lock_files: publish makes a name readable with its text; a second publish of it answers false and leaves the
    text; remove answers true then false; read of an absent name is None; list is sorted and holds exactly the names
    published and not removed.
  - pid_probe: the store's own pid is alive, and pid_alive agrees with pid_state (Alive or not) for it.
  - this_process: pid answers the same on every call; host_name is one word with no whitespace or control character.
  - clock: unix_nanos is past 2020-01-01 and never goes back; unix_nanos and monotonic each advance by at least what
    each sleep asked.
  - entropy: two fills of 16 bytes differ.
- **Who runs the store suites.** oplog-files' `tests/contract.rs`, in a throwaway folder per case, so a zit of the
  oplog zone; oplog-memory's `tests/contract.rs`, in memory, so a zut.
- **The wave 3 suites:** `contract::log_ops`, `file_system` and `runner`.
  - log_ops: an apply moves its refs and reads back Done; the same key again answers Repeated; an old value that no
    longer holds moves nothing; values read back with their record; a protected ref moved backward is refused; a
    free lock runs the work and is free again after; a held lock answers HeldLockError naming its holder; an unknown
    op id has no open intent; two op ids, and two change ids, differ. Its factory gives a fresh owner over a fresh
    git-memory. Since Log and LogMemory borrow their git, and the lock and step methods are `where Self: Sized`, the
    owner names a concrete type: `pub trait LogOwner { type Log<'a>: LogOps where Self: 'a; fn log(&self) ->
    Self::Log<'_>; }` in `wuji_api::contract` beside StoreOwner. The cases take two hooks, as op_log_file takes
    write_log: `git: Fn(&O) -> &G`, with `G: GitRefs + GitObjects + GitHistory`, the git the owner's log moves refs
    in, for the cases that make commits; and `hold`, which holds a lock as another holder.
    `contract_cases!(log_ops, factory, git, hold)`. LogOwner gives only the log, as StoreOwner gives only the store.
  - file_system: write_whole then read gives the bytes back, and a second write replaces them; read, list and entry
    of nothing answer None; append_line after a torn tail starts a line of its own; remove_file and remove_tree
    answer true then false; rename moves a file, and moves a folder with everything in it, as both real systems
    do; list is sorted; entry tells a file, a folder and a link apart, and
    gives a link's target without following it; clone_tree's answer and the target agree. An owner whose file
    system clones here answers Shared or Copied, holding the source's files, and Kept on a repeat. One that cannot
    clone here answers Refused, holding none of them. The real clone refuses every dir on Linux and every other Unix
    but macOS, and the stand-ins always copy, so each answers as its owner says and none can pass by refusing.
    measure_tree counts what was written, a link counting the length of its target's text, and answers as newest
    the later of two times the owner set on two files (times after the present, so no folder's own time is newer);
    realpath_forgiving of a path through a link with a missing tail answers the link's target with the tail
    appended, and of a path that exists answers it resolved. Its factory gives a `FileSystemOwner` (in
    `wuji_api::contract`): the FileSystem; a fresh root folder the cases work under; `make_link`, since the trait
    makes no link; `clones() -> bool`, whether its file system can clone a build dir on this platform (wuji-system's
    owner: true on macOS and Windows, false elsewhere; the stand-ins' owners: true); and `set_mtime(path, secs)`,
    which sets a file's modified time, since the trait sets none (the real owner through std's File::set_modified,
    the stand-in's through Memory::set_mtime). Given a link, it follows it and sets its target's time, on both
    sides. It is for files only. The real owner given a folder answers the error opening it gives (EISDIR on Unix),
    and no case calls it on one. `make_unreadable(path) -> bool` (ADR 0157, ADR 0184) makes a folder's listing
    refused, as a mode-000 folder's is, for list, measure_tree and remove_tree alike, and answers true; false
    declines, where the file system cannot make one (wuji-system's owner on Windows), and that case then checks
    nothing. The real owner sets mode 000; system-memory's owner calls refuse_listing ("What a test can set",
    system-memory). Two cases use it: measure_tree's failing entry below `path`, and the target itself, where a
    folder made unreadable answers entry as a folder and list, measure_tree and remove_tree each refuse it with
    PermissionDenied, removing nothing (Orc #28970, gitio uykptxqq#2). Further cases on a folder made unreadable
    (Orc #29072): create_dir, a new file and a rename into it each answer PermissionDenied and write nothing; and a
    rename across parents and clone_tree from a marked source each answer as the real file system does. A rename
    over an empty folder made unreadable answers PermissionDenied and leaves both where they were. The mode-000
    cases model macOS (Orc #29276, gitio pnvzsyms): macOS refuses that rename with EACCES (proven on real macOS by
    folders' run and Kong's probe), while Linux checks only the parents for a rename and likely replaces the folder.
    So the real owner's rename-over case skips off macOS, beside make_unreadable's own skip, and system-memory and
    git-memory's TestFiles refuse it on every OS. The rest run on wuji-system's owner on macOS and on the stand-ins'
    owners. The hooks are the test owner's, not FileSystem's: no caller of the trait needs them.
  - runner: a program's exit code and output come back; a program past its limit is ended and answers as
    run_formatter_child answers a timeout. Its factory gives a `RunnerOwner` (in `wuji_api::contract`): the Runner,
    and the two programs the cases run, `exits_with` (one that exits with a given code and output) and `runs_past`
    (one that runs past the limit). The real side names programs every platform has; the stand-in sets the answers
    for the names it gives.
- **Who runs them.** oplog's tests run log_ops against `Log` over oplog-memory's store and git-memory, and
  oplog-memory's against LogMemory: both in memory, so zuts of the oplog zone. wuji-system's `tests/contract.rs` runs
  file_system and runner in a throwaway folder (a zit of the folders zone); system-memory's runs them in memory (a
  zut). The folder suite now also runs against git-memory over system-memory (a zut of the gitio zone).
- **Real only, never a case.** Racing publishers in two processes; the spellings of one lock (ADR 0046); a log path
  that is no regular file (Io); the syncs; zombie, reaped and other-host probes; the host name equal to what
  `hostname` prints; the rename's folder layouts. Each is oplog-files' own test. For wave 3: a clone that is truly
  copy-on-write; free bytes equal to the system's; two volumes; a folder rename refused by a non-empty target (os
  error 66 on macOS); a timed-out program's grandchildren ended with it, by process group and by job object. Each
  is wuji-system's own test, and an OS-specific one runs on that OS (rule 18).
- **The wave 4 suites (ADR 0132):** `contract::join_ops` and `snapshot_ops`, and new cases in log_ops and
  file_system.
  - join_ops: a replay with an onto the git lacks answers OntoMissing, before its tip is looked at; a tip the git
    lacks answers TipMissing, by ref and by id; a range whose base is its tip answers Clean(onto) with no mapped
    commits and nothing settled; settle_receipts of a Clean outcome answers it as given with nothing settled. Its
    factory gives a `JoinOwner` (in `wuji_api::contract`, as LogOwner): `type Join<'a>: JoinOps`, `fn join(&self) ->
    Self::Join<'_>`. The cases take one hook, `git: Fn(&O) -> &G`, with `G: GitRefs + GitObjects + GitHistory`, for
    the cases that make commits. read_marked_files and write_conflicted_files have no case: the stand-in answers
    them only from what the test set.
  - snapshot_ops: an absolute named path and one with a `..` part are refused, naming the path, before anything is
    read; no named paths answer Same. Its factory gives a `SnapshotOwner`, as JoinOwner, with one `git` hook whose
    `G` is also bound by GitRepo and GitFolder, since commit_paths reads the folder.
  - log_ops gains: a free lock taken by with_lock runs the work and is free again after, and a held one answers
    HeldLockError naming its holder; open_remote_intent answers Opened, then AlreadyOpen for the same key while it
    is open; close_intent Done closes it, so read_marked_log shows it closed and a third open with the key answers
    Repeated; host_name answers a name that is not empty.
  - file_system gains: a file written by write_whole_executable is runnable; nothing there, a folder and a broken
    link are not; a file written by write_whole is not runnable on Unix and is elsewhere.
  - **Who runs them.** join's tests run join_ops against `Join` over git-memory and system-memory, and
    join-memory's against JoinMemory over git-memory, since JoinMemory takes no FileSystem: both zuts of the join
    zone. snapshot's tests run snapshot_ops against `Snapshot` over git-memory and system-memory, and
    snapshot-memory's against SnapshotMemory, which takes neither: zuts of the snapshot zone. log_ops and file_system run where wave 3 runs them.
  - **Real only, never a case.** Everything join and snapshot do beyond those shapes: a replay that maps commits, a
    conflict, receipts settled, a resolved commit, the range start past origin, written conflicted files, a
    commit of named paths. Each is join's or snapshot's own test, as today; the stand-ins answer them from what a
    land test sets.
- **The wave 5 suites (ADR 0142):** `contract::folders_ops` and `land_ops`, with a `FoldersOwner` and a
  `LandOwner` as JoinOwner, and new cases in join_ops, snapshot_ops, log_ops, file_system and runner for the new
  methods.
  - folders_ops and land_ops hold the shapes the set's preflights name for the stand-ins to answer themselves
    (above), and nothing else.
  - A new LogOps, FileSystem or Runner method gets a case wherever its stand-in holds state, as wave 4's did. A new
    JoinOps or SnapshotOps method gets one only for a shape JoinMemory or SnapshotMemory answers itself.
  - **Who runs them.** folders' tests run folders_ops against `Folders` over git-memory, LogMemory and
    system-memory, and folders-memory's against FoldersMemory; land's run land_ops against `Land` over git-memory,
    LogMemory, JoinMemory, SnapshotMemory and system-memory, and land-memory's against LandMemory. These are zuts of
    each zone.
  - **Real only, never a case.** Everything folders and land do beyond those shapes stays their own tests, as
    today. The stand-ins answer it from what a verbs test sets.
  - **`contract::folder_records`** (ADR 0185), behind the contract feature, generic over FolderRecords with a
    `FolderRecordsOwner` as FoldersOwner is. It holds the four methods' answers every owner gives alike; the
    order's preflight names the cases. folders runs it against `Folders` as it runs folders_ops, folders-memory
    against FoldersMemory, and verbs' tests against verbs' own four-method stand-in (verbs takes the contract
    feature as a dev-dependency), so that stand-in cannot drift from the real record (house rule 6). FoldersMemory
    computes no read or rewrite: it answers what its owner queued, so on it the success rows prove only that those
    queued answers come back as the case expects, and the record's real behaviour is proven on Folders (Orc #29408).

## Tests

- **wuji-types:** zut for each pure method, by its conditions.
- **wuji-api:** the cases, run by gitio and git-memory as above, and the zut of each of its three free functions (wave 5, ADR 0183). The
  crate has no other test.
- **gitio:** the contract cases, plus gitio's own conditions that the suite cannot hold:
  - each conversion from a ccvcslib answer;
  - hooks and signing;
  - the version floor;
  - a git that is missing or fails.
- **git-memory:** the contract cases, plus what a test can set on it (above).
- **oplog-files:** the store cases, plus its real-only tests (above) and the probes' parsers as zut.
- **oplog-memory:** the store cases and the log_ops cases, plus what a test can set on it.
- **wuji-system:** the file_system and runner cases, plus its real-only tests (above).
- **system-memory:** the file_system and runner cases, plus what a test can set on it.
- **join-memory and snapshot-memory (wave 4):** the join_ops and snapshot_ops cases, plus what a test can set on
  them.
- **folders-memory and land-memory (wave 5):** the folders_ops and land_ops cases, folders-memory the
  folder_records cases too (ADR 0185), plus what a test can set on them.
- **Wave 1 is done when:**
  - the five suites pass on gitio and git-memory, and the folder suite passes on gitio;
  - every listed crate has its CONDITIONS.md (SPEC-layers): gitio, wuji-types, wuji-api, git-memory and testkit;
  - the dependency check passes with its first allowlist (written in wave 2's set instead, SPEC-layers);
  - `ccjin prove --level zut` and `ccjin prove --level zit` are clean on those crates.
- **Wave 2 is done when:**
  - the six store suites pass on oplog-files and oplog-memory;
  - oplog's own tests reach the store only through oplog-memory and git only through git-memory (SPEC-oplog "Wave
    2");
  - oplog, oplog-files and oplog-memory have their CONDITIONS.md, and wuji-api's and wuji-types' gain the wave's
    items;
  - none of those crates' tests is deeper than 3 links, and the dependency check passes with oplog's lines as
    SPEC-layers gives them;
  - the zone's tests are clean on those crates: `ccjin prove --level zut` and `--level zit`, or, while Jin is off
    for Wuji, `make zone-test-one` green on each.
- **Wave 3 is done when:**
  - log_ops passes on oplog's Log and on LogMemory; file_system and runner pass on wuji-system and system-memory;
    the folder suite passes on git-memory;
  - folders', snapshot's and join's own tests reach git only through git-memory, the op log only through LogMemory,
    and the disk and programs only through system-memory (SPEC-folders, SPEC-snapshot and SPEC-join "Wave 3");
  - join's ReplayGit and ReplayGitFake are gone;
  - folders, snapshot, join, wuji-system and system-memory have their CONDITIONS.md, and wuji-api's, wuji-types',
    oplog's, oplog-memory's and git-memory's gain the wave's items;
  - none of those crates' tests is deeper than 3 links, and the dependency check passes with the allowlist SPEC-layers
    gives for wave 3;
  - the zones' tests are clean on those crates, as for wave 2.
- **Wave 4 is done when:**
  - join_ops passes on join's Join and on JoinMemory, snapshot_ops on snapshot's Snapshot and on SnapshotMemory,
    and log_ops' and file_system's new cases pass where wave 3's do;
  - land's own tests reach git only through git-memory, the op log only through LogMemory, join only through
    JoinMemory, snapshot only through SnapshotMemory, and the disk and programs only through system-memory
    (SPEC-land "Wave 4"), and land's pure parts (the guard's decisions, the evidence items, the verdicts) are
    tested alone;
  - land, join-memory and snapshot-memory have their CONDITIONS.md, and wuji-api's, wuji-types', join's,
    snapshot's, oplog's, oplog-memory's, wuji-system's, system-memory's and git-memory's gain the wave's items;
  - land depends on wuji-api and wuji-types only, so its own chain is 2 links (the plan's "from 3 links to 2");
    none of those crates' tests is deeper than 3 links; and the dependency check passes with land's four lines
    gone (SPEC-layers);
  - the zones' tests are clean on those crates, as for wave 2.
- **Wave 5 is done when:**
  - folders_ops passes on folders' Folders and on FoldersMemory, land_ops on land's Land and on LandMemory, and
    the grown traits' new cases pass where their suites run;
  - verbs' own tests reach everything below it only through the stand-ins (SPEC-cli "Wave 5"), and cli holds only
    the program's end-to-end tests and the dependency check;
  - gitio's inherent methods other than `Git::new` are gone and its `repo` field is private; oplog has no path
    form and no dependency on oplog-files (SPEC-oplog "Wave 5");
  - verbs, folders-memory and land-memory have their CONDITIONS.md, cli's names its own functions (SPEC-layers),
    and every crate the wave touched gains the wave's items;
  - verbs depends on wuji-api and wuji-types only; no test outside cli is deeper than 3 links; and the dependency
    check passes with an empty allowlist (SPEC-layers);
  - the zones' tests are clean on those crates, as for wave 2.
