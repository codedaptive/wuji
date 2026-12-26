# SPEC land: index

From wave 4 crate `land` depends on wuji-types and wuji-api only (below). One file per order here.

## Wave 4: land over the traits (ADR 0132)
- **What land is.** The logic: squash, would-it-merge, re-review, land, publish, after a publish, the guard, bisect,
  backup, evidence, hotfix, squash part, squash request, promote. It reaches git through the git traits, the op log
  through LogOps, join through JoinOps, snapshot through SnapshotOps, and the disk and other programs through
  FileSystem and Runner (SPEC-api). It holds no `std::fs`, `std::process`, clock, `libc` or `windows-sys` call, and
  depends on no gitio, oplog, join or snapshot.
- **Git.** Each function that takes a git takes `&G`, `G: ?Sized` bound by the git traits it calls. gitio's `Git`
  goes from land.
- **The op log.** `log: &L`, `L: LogOps`, as SPEC-folders "Wave 3" says. The lock, the remote intents, the marked
  log and the host name come from LogOps' wave 4 methods, and the pure parts (open_intents, op_label, the trailer
  and JSON functions) from wuji-types.
- **The guarded origin.** A function that reached the guarded origin's repository by its path (read_origin_judged,
  push_guarded_origin) takes that repository's git and Log from its caller instead, as
  `origin: Option<(&G2, &L2)>`: Some when the config's remote is a guarded origin on this machine, None otherwise.
  land judges it no further. It takes the origin's land lock and runs its recover through that Log. The
  KillPidProbe it gave with_lock is the probe the program builds that Log's store with.
  - **Finding it.** land keeps the rule and exposes it in two public functions; the caller (cli) runs them in turn and
    builds the handles only for a guarded origin. Whether a path is absolute is judged by wuji-types'
    git_reads_absolute (SPEC-api), not by land (Orc #29045).
    - `local_origin(git: &G, remote) -> Result<Option<PathBuf>, GitError>`, `G: ?Sized + GitRepo + GitRemote`: the
      remote's first push URL as a repository path on this machine, by today's local_origin_path rule: a `file://`
      URL; a path git_reads_absolute calls absolute on this platform, as it stands (on Windows one starting with `/`
      or `\` is rooted, as git reads it, and so is a drive path; on Unix only `/` roots a path); a drive path
      (`C:/x`, `C:\x`) on any platform, as it stands; else a relative path, under git's toplevel. None for no push
      URL, an empty URL or one that names a host.
    - `origin_guarded(origin_git: &G2, fs: &dyn FileSystem) -> bool`, `G2: ?Sized + GitRepo`: true when origin_git's
      common_dir answers and fs's entry finds guard.json there (06). A common dir or an entry that cannot be read is
      false, as today.
    - cli: local_origin on its git; with a path, gitio's `Git` there and origin_guarded on it; when guarded, the Log
      over that git with its store at that common dir. Every other answer is None. A remote that is no repository
      on this machine has nothing to build, so the handles cannot be required.
- **Join and snapshot.** `join: &J`, `J: JoinOps + ?Sized`, and `snapshot: &S`, `S: SnapshotOps + ?Sized`: each
  call of a join or snapshot function becomes a call of its method. Bisect's probe calls `runner.run` and
  wuji-types' decide_group_run_end. A commit's trailers are GitObjects' `trailers` and wuji-types'
  pick_wuji_trailers.
- **The disk.** The guard's guard.json and hooks (a hook through write_whole_executable), its chain hooks (list,
  entry and runnable), the landing state, the zone replay state and the evidence rule go through FileSystem. land
  keeps the text, the names and the decisions. write_replacing and its own temp names go, since write_whole makes
  its own. An io error names the file land asked for. Three uses take these routes:
  - **A hook that exists but cannot run** is made runnable by writing it whole again with write_whole_executable:
    read, then the same bytes. FileSystem has no chmod, and a rewrite leaves the hook whole at every instant.
  - **The guard's packed values** are read from `<common>/packed-refs` through FileSystem's read, `<common>` from
    GitRepo's common_dir, and land's packed_ref parser keeps reading them (06, "A pack of the refs"). GitRefs'
    list_refs will not do: it answers a ref's resolved value, packed and loose alike, and the guard needs the
    packed copy apart from the loose one.
  - **Bisect's probe folder** is in the folder the caller gives (`probe_root`; cli gives the system temp dir), named
    `wuji-bisect-<op id>` with the id from the log's new_op_id, which is new on every call (07). land reads no
    temp dir and no process id.
- **Argument order.** `git`, then `log`, then `origin` where taken, then `join`, `snapshot`,
  `fs` and `runner` where taken, then the arguments as before.
- **No path forms.** Every caller of land (cli) changes in the wave's set: the program builds the real ones and
  passes them in (SPEC-layers "A crate not yet converted").
- **Tests.** land's own tests reach git only through git-memory, the op log only through LogMemory, join only
  through JoinMemory, snapshot only through SnapshotMemory, and the disk and other programs only through
  system-memory. Its pure parts (guard_decide and its forms, the hooks-path verdicts, the evidence items, the
  probe outcome) are tested alone as zuts. What the stand-ins cannot hold goes to its owner:
  - a push, fetch or ls-remote to a real remote, a hook git runs (the guard refusing a push), signing, and a run
    killed mid-push with its worker: Nagatha's RIT (`tests/land_rit`, moved as it is) or the program's end-to-end
    tests;
  - a replay that maps commits, a conflict, a commit of named paths: join's and snapshot's own tests, the land test
    setting the answer on JoinMemory or SnapshotMemory;
  - exec bits on real files: wuji-system's own test of write_whole_executable and runnable, on Unix;
  - a test that asserts which git calls land made: the outcome on git-memory instead, as SPEC-join "Wave 3" says.

## Wave 5: land for verbs (ADR 0142)
- **`Land` implements LandOps** (SPEC-api "Wave 5", its LandOps table): one method for each of the 42 land
  functions with a git, a file or a process in them that cli's code calls today, each one call of the function. It
  is made over the git, the log, the guarded origin's Option, the join, the snapshot, the FileSystem and the Runner,
  the handles land's functions take (argument order, above). WO-land-15's release-line functions join the table
  when that order joins.
- **Not methods.** `local_origin` and `origin_guarded` stay public functions for the program, which calls them to
  build the handles Land is made with ("The guarded origin", above). The pure parts verbs calls move to wuji-types
  (SPEC-api, wuji-types "wave 5"): guard_decide_with_packs with guard_decide, which it calls (the evidence
  forms go, ADR 0160), decide_chained_hook, decode_zone_replay_state,
  evidence_items_text, is_evidence_name and squash_part_refs_joined, with the types verbs names. land's own code
  calls them there.
- **land-memory** is LandMemory (SPEC-api), in the land zone. The pure refusals it answers itself come from
  wuji-types, as land's do.
- **Rules for every order (below), from wave 5.** "The caller (cli)" there is verbs. It holds lock `land`, runs
  recover, reads folder records and moves folders, through LogOps and FoldersOps.
- **Unchanged.** Every land function and land's own tests.

Rules for every order:
- `LandRefs {origin_branch, integration_branch, remote}` comes from the caller on every call. Wuji holds
  no default names. The protected branches are the origin branch and each branch guard.json's `protected` list
  names (06, ADR 0103); integration is guarded but may go back to origin. The origin branch moves by publish, and
  a listed branch only by promote (14).
- The caller (cli) holds lock `land` and has run oplog recover, reads folder records, and moves folders. Release
  lines (15) are the exception: they take no lock.
  land moves refs only, every move through oplog apply or apply_protected, with its expected old value.
- Who may land and in what order are the caller's. Whether a squash is approved and the
  integration commit proven is the caller's to decide and to record; land and publish refuse a commit that lacks
  the evidence the repository's rule names (10-evidence.md, ADR 0031). land checks only what git can show: the
  evidence records are git refs.
- Tests: ZUT for decisions and parsers on data; RIT (Nagatha) on throwaway repositories, with a throwaway
  bare repository as the remote.

| Order | File | Needs first |
|---|---|---|
| WO-land-1 squash, would-it-merge | 01-squash.md | nothing new: can start now |
| WO-land-2 re-review diff | 02-rereview.md | nothing new |
| WO-land-3 land, back out | 03-land.md | WO-land-1 |
| WO-land-4 publish | 04-publish.md | WO-land-3, WO-gitio-13 (push, fetch) |
| WO-land-5 after a publish | 05-after-publish.md | WO-land-4 |
| WO-land-6 the guard | 06-guard.md | WO-oplog-9 (WUJI_OP), WO-gitio-13 (hooks path) |
| WO-land-7 bisect | 07-bisect.md | WO-gitio-13 (first_parent_list); a gitio fill of the probe worktree; snapshot's exported runner (WO-snapshot-5) |
| WO-land-8 backup to the remote | 08-backup.md | WO-gitio-13 |
| WO-land-8c push_checkpoint, for ccwuji save-push (ADR 0128); WO-land-push-branch makes it push_branch (ADR 0162, SPEC-checkouts) | 08-backup.md | WO-gitio-push-unreachable (GitError is_unreachable, is_pre_push_refusal); gitio ls_remote, push_labelled, is_ancestor and oplog's remote intents and history are built |
| WO-gitio-13, WO-oplog-9 | 09-below.md | - |
| WO-land-10 evidence: the record, the rule, the checks in land, publish and the guard (ADR 0031) | 10-evidence.md | WO-land-3, WO-land-4, WO-land-6 |
| WO-land-11 a hotfix publish, and the zones after it (ADR 0048) | 11-hotfix.md | WO-land-4, WO-land-5, WO-land-6, WO-land-10 |
| WO-land-12 a squash of part of a zone: a fix folded in, or a request held back (ADR 0050) | 12-squash-part.md | WO-land-1, WO-land-5; join's replay_mapped_by_id (SPEC-join WO-join-8) |
| WO-land-13 a squash of one request on its own ref, landed without its zone's squash (ADR 0101) | 13-squash-request.md | WO-land-1, WO-land-3, WO-land-4, WO-land-5, WO-land-12 |
| WO-land-14 protected branches: the guard's list, and promote, their one move (ADR 0103) | 14-promote.md | WO-land-4, WO-land-6 |
| WO-land-15 release lines: the policy, the plan, add-release's writes and discovery (ADR 0131) | 15-release-lines.md | wave 4 (land over the traits); the gitio lane's same-id guard and no-move contract cases (SPEC-api); WO-gitio-push-unreachable (GitError is_unreachable) |
