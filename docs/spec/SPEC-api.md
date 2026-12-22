# SPEC api: wuji-types, wuji-api and their implementations (ADR 0107 wave 1, ADR 0120 wave 2)

These crates are the bottom of the layers in SPEC-layers.
- `wuji-types` holds the data every crate passes around.
- `wuji-api` holds the traits the logic crates reach git (wave 1) and the op log's store (wave 2) through.
- `git-memory` is the git traits' stand-in.
- `oplog-files` is the op log store's real implementation, and `oplog-memory` its stand-in (wave 2).

wuji-types, wuji-api and git-memory belong to the gitio zone; oplog-files and oplog-memory to the oplog zone.
Depending on wuji-types, wuji-api and their traits never pulls in git, a file, a process or the clock.

## wuji-types (data)

- **What moves in.** Every type gitio's public surface exports, with the pure methods each has:
  - `Oid`, with parse, as_str, Display and is_zero (true only for an id of all zeros);
  - `GitError`, with display, is_killed_by_signal, is_unavailable, is_identity_unknown (ADR 0108), refusal and
    signing_failed. is_identity_unknown is true when git's stderr holds any of `Author identity unknown`,
    `Committer identity unknown`, `unable to auto-detect email address` or `empty ident name`;
  - `ConfigSetting {value, scope, origin}` (ADR 0108): a config key's value as git uses it, the ConfigScope it came
    from and the file that set it. `HooksPathSetting` is a type alias of ConfigSetting; the alias goes with the
    re-export in the last wave;
  - BaselineQuery, CommitInfo, ConfigScope, EntryKind, Exclude, FetchRefOutcome, FolderMoveOutcome,
    HookedCommitOutcome, HookedCommitRefusal, IndexTreeError, MergeTreeOutcome, NestedPin,
    OperationLabel, PatchId (with parse and as_str), PathKind, Person, PushLease, PushOutcome, PushRef,
    PushRefusal, RefUpdate, ReplayOutcome, SigningFailed, StatusPaths, TreeEntryError, TreeEntryKind,
    TreeWithPathsAnswerError, TreeWithPathsRefusal, UpdateRefsOutcome, Version (with parse and the floor), Worktree;
  - the pure path functions `path_text` and `git_path`;
  - the line diff join used, moved down so git-memory's patch_id shares it: `split_lines(bytes) -> Vec<&[u8]>`
    (each line keeps its `\n`; a last line without one is a line), `LineHunk {old_start, old_count, new_start,
    new_count}` (0-based line numbers) and `line_diff(old, new) -> Vec<LineHunk>`, a Myers shortest edit over
    split_lines' lines, its hunks in order, none for equal inputs.
- **What moves in from oplog (wave 2).** The data the op log's store traits answer with: `OplogError`,
  `LockError`, `LockRecord`, `RefMove`, `PidState`, and `RenameError`, which the rename's folder step (oplog-files)
  and refs step (oplog) both answer, each as SPEC-oplog defines it, with its Display and pure
  methods (LockError's removed_guards and with_removed_guards among them). oplog re-exports them, as gitio does its
  own, until the last wave.
- **What stays in gitio.**
  - `realpath_forgiving`, which reads the file system.
  - `SystemVersion`, which only gitio's own `version` reads.
  - Every conversion from a ccvcslib answer (`*_from_vcs`, the GitError a VcsFailure gives, and the like). They
    become plain functions in gitio, since wuji-types does not depend on ccvcslib.
- **An Oid is made outside wuji-types only by `Oid::parse`.** gitio makes its ids through it.
- **The re-export.** gitio re-exports these items (`pub use wuji_types::...`), so a crate that imports them from
  gitio builds unchanged.
  - Each crate's wave changes its imports to wuji-types.
  - The last wave removes the re-export.
- **Dependencies:** std only.

## wuji-api (interface): the git traits

- **What the methods are.** Each method has the name, arguments and answer of gitio's method of the same name
  (SPEC-gitio, SPEC-gitio-3). A caller changes nothing but the import. The traits are cut by subject, so a function
  states what it touches, and a stand-in needs only those.

  | Trait | Methods |
  |---|---|
  | GitRepo | repo (the folder each call works in, `&Path`), at (the same kind of handle on another folder, as `Git::new` gives), common_dir, git_dir, toplevel, hooks_path, hooks_path_setting, config_setting (ADR 0108), version, output_chars |
  | GitRefs | read_ref, list_refs, rev_parse, check_ref_format, update_refs, update_refs_labelled |
  | GitObjects | commit_info, object_bytes, trailers, with_trailers, tree_of, tree_entry, tree_entry_kind, tree_entry_typed, write_blob, tree_of_files, tree_with_blobs, tree_with_paths_answered, commit_tree |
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
  and deleted there. The op log's store traits join wuji-api in wave 2 (below). The traits for what oplog, folders,
  snapshot and join give the crates above them join it in wave 3, with their first users.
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
- **What is not here.** The callers' trait over oplog's own functions (apply, recover, the locks, as SPEC-layers'
  "Calls between logic crates" asks) joins wuji-api in wave 3 with its first users, as GitFolder's stand-in does.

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
  lends them to oplog's logic. `Files::of_lock(lock_file: &Path) -> Files` is the same with its locks folder the
  lock file's own folder. Only oplog-files knows the store's layout.
- **Dependencies:** wuji-api, wuji-types, getrandom, and libc on Unix.

## oplog-memory (implementation): the op log store's stand-in (wave 2)

- **What it is.** `oplog_memory::Memory::new(common: &Path)` implements all six store traits in memory, and
  `store(&self) -> OplogStore<'_>`. `common` is used only for the paths its messages name.
- **State.** The log's bytes; the lock files by name, publish exclusive under one Mutex; a state per pid; its own pid
  (alive) and host name; a clock whose sleep advances both of its times by the time asked, never waiting; and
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

## git-memory (implementation): the git stand-in

- **Which traits, and when.** It implements GitRepo, GitRefs, GitObjects, GitHistory and GitRemote in wave 1.
  GitFolder comes in wave 3, whose crates are its first users.
- **State.** All in memory: blobs, trees and commits by id; refs; a symbolic HEAD; the repository folders, given
  when the stand-in is made, which `repo`, `common_dir`, `git_dir` and `toplevel` answer; and its remotes.
  - `at` gives a handle on another folder that shares the objects and refs.
- **Ids.** An id is 40 or 64 lowercase hex characters, a hash of the object's own bytes, so the same object always
  has the same id. It need not be git's id.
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
- **Remotes.** A remote is another git-memory, registered by name, so fetch_ref, ls_remote and push_labelled move
  refs and objects between two stand-ins. The lease is judged as git's is.
- **What a test can set.**
  - It can make a named method fail once with a given GitError, so a logic test reaches its error paths.
  - It can read back every labelled write's OperationLabel.
  - It can set the git version `version` answers (`set_version`); a new stand-in answers `Version::FLOOR`.
  - None of these is part of the contract suite.
- **Hooks and signing.** git-memory runs no hook and signs nothing. Their cases are gitio's own tests.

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
- **Real only, never a case.** Racing publishers in two processes; the spellings of one lock (ADR 0046); a log path
  that is no regular file (Io); the syncs; zombie, reaped and other-host probes; the host name equal to what
  `hostname` prints; the rename's folder layouts. Each is oplog-files' own test.

## Tests

- **wuji-types:** zut for each pure method, by its conditions.
- **wuji-api:** the cases, run by gitio and git-memory as above. The crate has no other test.
- **gitio:** the contract cases, plus gitio's own conditions that the suite cannot hold:
  - each conversion from a ccvcslib answer;
  - the receipt and identical-untracked takes of folder_move_with_receipts;
  - hooks and signing;
  - the version floor;
  - a git that is missing or fails.
- **git-memory:** the contract cases, plus what a test can set on it (above).
- **oplog-files:** the store cases, plus its real-only tests (above) and the probes' parsers as zut.
- **oplog-memory:** the store cases, plus what a test can set on it.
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
