# SPEC api: wuji-types, wuji-api and git-memory (ADR 0107, wave 1)

These three crates are the bottom of the layers in SPEC-layers.
- `wuji-types` holds the data every crate passes around.
- `wuji-api` holds the traits the logic crates reach git through.
- `git-memory` is the git traits' stand-in.

They belong to the gitio zone. Depending on wuji-types, wuji-api and their traits never pulls in git.

## wuji-types (data)

- **What moves in.** Every type gitio's public surface exports, with the pure methods each has:
  - `Oid`, with parse, as_str and Display;
  - `GitError`, with display, is_killed_by_signal, is_unavailable, is_identity_unknown (ADR 0108), refusal and
    signing_failed;
  - BaselineQuery, CommitInfo, ConfigScope, EntryKind, Exclude, FetchRefOutcome, FolderMoveOutcome,
    HookedCommitOutcome, HookedCommitRefusal, HooksPathSetting, ConfigSetting (ADR 0108), IndexTreeError, MergeTreeOutcome, NestedPin,
    OperationLabel, PatchId (with parse and as_str), PathKind, Person, PushLease, PushOutcome, PushRef,
    PushRefusal, RefUpdate, ReplayOutcome, SigningFailed, StatusPaths, TreeEntryError, TreeEntryKind,
    TreeWithPathsAnswerError, TreeWithPathsRefusal, UpdateRefsOutcome, Version (with parse and the floor), Worktree;
  - the pure path functions `path_text` and `git_path`.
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
  and deleted there. The traits for the op log (wave 2), and for what folders, snapshot and join give the crates
  above them (wave 3), join wuji-api in their waves.
- **Dependencies:** wuji-types and std.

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
- **Ids.** An id is 40 lowercase hex characters, a hash of the object's own bytes, so the same object always has
  the same id. It need not be git's id.
- **Merges.** merge_tree and replay merge path by path:
  - a path only one side changed takes that side;
  - a path both sides changed to the same entry is clean;
  - a path both sides changed to different entries is conflicted.

  Git merges some such paths line by line. The contract suite holds no case where the two would answer
  differently. A logic test that needs a line-by-line merge is not a logic test.
- **Remotes.** A remote is another git-memory, registered by name, so fetch_ref, ls_remote and push_labelled move
  refs and objects between two stand-ins. The lease is judged as git's is.
- **What a test can set.**
  - It can make a named method fail once with a given GitError, so a logic test reaches its error paths.
  - It can read back every labelled write's OperationLabel.
  - Neither is part of the contract suite.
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
- **Wave 1 is done when:**
  - the five suites pass on gitio and git-memory, and the folder suite passes on gitio;
  - every listed crate has its CONDITIONS.md (SPEC-layers): gitio, wuji-types, wuji-api, git-memory and testkit;
  - the dependency check passes with its first allowlist;
  - `ccjin prove --level zut` and `ccjin prove --level zit` are clean on those crates.
