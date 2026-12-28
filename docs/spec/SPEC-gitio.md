# SPEC gitio

Wuji runs git as a program and links no git library. gitio is the only
crate through which Wuji reaches git, and it reaches git only through ccvcslib (below). Depends on ccvcslib,
wuji-types, wuji-api and std (a crate for temp dirs is allowed in dev-dependencies only).

- **gitio implements the git traits** (SPEC-api, ADR 0107). `Git` implements every wuji-api git trait, and its
  contract suites run on it (SPEC-api, "Contract suites").
  - Its plain types (Oid, GitError, the answers and requests below) live in wuji-types. gitio re-exports them, so a
    caller's `gitio::` path still works, until the set after wave 4 that removes the re-exports (SPEC-api "The
    re-export", ADR 0141).
  - Its inherent methods and the `pub repo` field stay until wave 5 (SPEC-api). So wave 1 changes no caller. In
    wave 5 every inherent method but `Git::new` goes into its trait impl, and `repo` becomes private (SPEC-api
    "gitio (implementation) in wave 1", ADR 0142).
  - This spec's sections name each operation as a method of `Git`. From wave 5 each is that trait method.
  - `push` and `range_diff` are deleted: nothing calls them. `system_version` stays private.

## Step 2: gitio asks ccvcslib (ADR 0003)
- **The pin.** The workspace depends on `ccvcslib = { git = "https://github.com/codedaptive/ccvcslib", rev =
  "affdbd88eed501f1aa4dde88fb64df9559a79272" }`, ccvcslib 1.0.8 on its branch `hotfix/fetch-ref-1.0.8`, pinned by
  exact rev because the tag v1.0.8 is not yet published (creator #30052, ADR 0190). When ccvcslib publishes v1.0.8,
  the pin names the tag again, as every pin before it did. Only gitio uses it. ccvcslib's
  `docs/spec/SPEC-wuji-questions.md` at the pinned commit is the contract for each question below; this spec does
  not repeat it. v0.6.0 is the first tag whose atomic push (q69a) carries the
  operation label and whose `files_as_tree` (q57) takes a partial copy's files ("An atomic push" and
  "`snapshot_tree_excluding`" below, ADR 0036); v0.6.1 reapplies no sparse checkout (q61, q74); v0.6.2 stops a git
  call given up on for being stuck or past its total limit with its whole process group. v0.6.5 never stops a
  bounded git write (read-tree, update-index, checkout-index, write-tree) as stuck, only at its total limit; it adds
  sparse_off (q85), which gitio calls for a whole folder ("A whole folder" below). In v0.6.6 a stopped sparse_off fill
  leaves no index, so a repeat writes every file. v0.6.9 runs the ref writes, move_refs (q52, `update-ref`) and
  put_on_branch (q53, `symbolic-ref`), with no time limit, so a slow guard hook no longer gets one killed
  mid-write: only a caller's deadline or cancel handle (`GitVcs::under`, its section 11) stops one, and a stop
  names any lock it left in `locks_left` (its section 19). Wuji gives none, so a ref write runs until git ends. A
  ref another write moves in its own work (q74's commit) keeps that write's limit. v0.6.13 runs q57's `add
  --sparse -A` as a bounded write too, so it is never stopped as stuck, only at its 60 s total limit: a quiet add on
  a loaded machine no longer fails a save's snapshot (`snapshot_tree_excluding`) or a folder move's take-in
  (its ccvcslib ADR 0072). v0.6.10 to v0.6.12 add questions 87 to 89 and change q83, none of which Wuji asks.
  v0.7.0 gives `VcsFailure` the args git ran with and the signal that ended it (its section 25; "A git that failed"
  below, ADR 0082). VcsFailure is now `#[non_exhaustive]`, so gitio and its tests build one with `VcsFailure::new`.
  Its other changes (rules 6 and 9 over questions 1 to 30, the floor checked by a run) change no answer Wuji reads:
  q1, q2 (changed_between) and q14 answer as before. No other signature Wuji calls changed, and no dependency.
  v0.7.1 masks a URL's user part, password included, in `VcsFailure`'s message and in the stuck-git stop notice, by
  the rule its args already follow (its section 25). It changes no API and no dependency.
  v0.7.2 answers NotAWorkingCopy, starting no git, for a folder that does not exist or is not a folder, where it
  answered Unavailable. gitio's own check comes first for a call given a folder ("A folder that is not there",
  below), so Wuji sees that answer only in the `Git`'s repository folder.
  v0.7.3 adds three methods and one field, changing no signature Wuji calls:
  - the signing forms `commit_tree_signed_if_configured` and `commit_with_hooks_signed_if_configured`, answering
    `Committed { signed, .. }` or `SigningFailed { output }` ("Wuji signs a commit whenever git would", below);
  - question 92, `config_origin(dir, key)`, which `hooks_path_setting` asks;
  - `VcsFailure::os_error`, set when git was found but would not start ("Why git could not be run", below).
  Its Unavailable now means only that no git was found, or that ccvcslib's own stuck or total limit stopped git. A
  git that would not start, a folder git may not enter, and output that could not be read are Failed.
  v1.0.0 is v0.7.3 renumbered under rule 17, with no code change. v1.0.1 to v1.0.3 count git's output as work and
  never stop a replay as stuck, and run q57's add with no time limit; v1.0.4 never stops for-each-ref as stuck.
  v1.0.6 answers q62 Refused, not Failed, for git's `Untracked working tree file ... would be removed by merge`,
  so a removal candidate can be taken out of the way (below, ADR 0104). v1.0.7 has q57, in a partial copy, keep
  `base`'s mode and id for every entry outside the cone, whether or not a file is on disk there. v1.0.8 answers
  q68 `MissingSource` when any line of git's exit-128 stderr is exactly `fatal: couldn't find remote ref
  <remote_ref>`, so a warning printed first (as Git for Windows can) no longer makes a missing source an error. It
  also answers `NotAWorkingCopy` on every OS when exit 128's stderr says `not a git repository` or `gitfile does
  not point to a valid repository`, in any case (ccvcslib CHANGELOG 1.0.7, 1.0.8).
- **What gitio is now.** gitio keeps Wuji's types (`Oid`, `GitError`, the typed answers) and the operations below,
  with their names and with the Returns of the tables further down. Each operation asks the ccvcslib question
  named in the table and converts the answer. gitio builds no git argument list. It reads two texts of git's
  itself: the version line, from which `Version::parse` reads the release in q71's `found` ("The version", below),
  and each admin folder's `gitdir` file under `<common>/worktrees/`, for `worktree_list`'s `admin_dir`. The request
  builders (`*_request.rs`, `*_requests.rs`), the parsers (`read_*.rs`) and the runner (WO-gitio-1) are gone.
  The rules ccvcslib's spec gives every question are ccvcslib's, and gitio drops its own copy of each: full ids
  and full ref names, nothing caller-given read as an option, reads that write no index, stored objects only, the
  time limits, the clearing of inherited git variables, and the cap of min(CPUs, 8) git processes per user (its
  section 6).
- **The four that waited ask v0.4.1** (ADR 0009), which answers them as gitio's own runs did. `set_index` (q61)
  sets the index whatever the folder's files hold. `folder_move_with_receipts` (q62) refreshes, then checks with a dry run with
  sparse checkout off, then moves, so an untracked file in the way is refused in a partial folder too.
  `tree_with_paths_answered` (q59) and `write_blob_paths` (q63) take a path starting with `-`.
- **An untracked file the move would write as it is, is not in the way** (ADR 0067). Such a file is untracked
  (absent from `old`'s tree and from the index), not ignored, and has the same bytes and mode as `new`'s entry at
  its path. When q62 refuses, gitio takes in every such file at once, found from the files, not from q62's answer
  (which names them too, "What a refusal names" below):
  1. It reads, objects only, the index and every file untouched: the index as a tree, I (index_tree, q58); the
     working copy's files as a tree, F (q57 from `old`, which leaves ignored files out, asked at the working copy's
     top, which q8 `working_copy_root` gives: q57 takes only a top, and the folder may be a subfolder of it); and
     the candidates, the paths where F differs from `old` (q2) that are absent from `old` and from I and whose
     entry in F, its blob id and its kind (q46: a file, an executable file, a link), equals `new`'s. It also reads
     the paths where `new` differs from `old` (q2 between the two commits), where removal candidates are found
     (below).
  2. No candidate of any kind (this one, or a receipt or removal candidate below): Refused as q62 answered, less the
     paths below, nothing changed.
  3. Otherwise gitio sets the index to I with the candidates laid on it from F (tree_with_paths_answered(I, F,
     candidates), q59; set_index, q61), so those files are tracked as they stand and every other index entry,
     staged work included, is as it was. It then asks q62 again, from `old` to `new` as before: never from the
     new index, which would let the move write over a staged change instead of refusing it. Moved: every file
     kept, nothing written over, the index at `new` with staged work on paths the move does not touch kept.
     Refused: gitio sets the index back to I and answers that refusal, less the paths below, nothing changed.
  On an unmerged index q62 fails before any refusal (git's read-tree asks for the index to be resolved first), so
  folder_move_with_receipts answers that failure and takes nothing in. A kill after the index step is finished by a repeat of the
  same call: the taken-in entries are then staged and equal to `new`'s, which git keeps, so they do not stop the
  move.
- **An untracked receipt in the way is overwritten** (ADR 0089). folder_move_with_receipts takes the caller's
  receipts: a predicate on paths, built from the config's `receipts` (SPEC-cli 01) as join's matcher is (SPEC-join WO-join-1
  "Receipts"). gitio reads no config and knows no patterns; a caller with none passes one that matches nothing.
  - A receipt candidate is a path that step 1's reading finds and that meets all of these:
    - F differs from `old` there;
    - it is absent from `old` and from I;
    - `new` holds it as a file or a link (a folder in `new` at that path is not a receipt candidate: the file
      stays in the way, as before);
    - F's entry there differs from `new`'s (an equal one is a take-in candidate above);
    - the predicate matches it.
  - A removal candidate (ADR 0104) is a path where `new` differs from `old` (step 1's second reading, not F's)
    that meets all of these. It is read there because the folder's copy may hold `old`'s own bytes, where F does
    not differ from `old`:
    - the folder holds an untracked file or link there: it is absent from I;
    - `old` holds it and `new` does not, so the move removes it, and git refuses (`would be removed by merge`)
      rather than delete a file the index does not track;
    - the predicate matches it.
    It is a receipt left where its tracked copy was taken out, and it is treated as a receipt candidate in every
    line below: deleted, then the move asked again, so the path ends absent, as `new` says. Any other path in that
    shape (one the predicate does not match) stays in the way, Refused as before.
  - When q62 refuses and there is any receipt or removal candidate, gitio deletes each such file from the folder before
    step 3. Only a file or a link is deleted, a link as a link: a folder at that path is left, and stays in the
    way. Step 3 then runs even with no take-in candidate, with I itself as the index, and so it does when q59
    refuses the take-in: the receipts are still deleted and the move goes on with I as the index. Its q62 writes `new`'s version where the folder's
    paths hold the path, and leaves it out where they do not.
  - A receipt is its tool's output, rewritten after every move, so it is not work. It is overwritten as an
    ignored file is, and receipts already settle to the side a merge moves onto.
  - What stays in the way as before: a file the predicate does not match, and a tracked receipt path with a
    local edit.
  - On a refusal, gitio sets the index back as above. The deleted receipts stay deleted, since their tool writes
    them again on its next run. That deletion is the one change a refused move leaves.
  - A kill after a deletion is finished by a repeat, which no longer finds that path in the way.
- **What a refusal names** (ADR 0067). q62's refusal names the path git stopped at and every other path the move
  changes that differs locally, in the index or in the files (its contract). git's two-tree merge keeps a path
  whose index entry already equals `new`'s, and its file as it stands, so that path never stops a move: every
  Refused gitio answers leaves out each named path whose entry in the index the refusal came from (I, or I with
  the candidates taken in) is `new`'s, the same file, executable file or link with the same blob id; the rest
  stay as q62 gave them. So a file taken in, a path staged as added equal to `new`'s, and a tracked path staged at
  `new`'s entry, edited on disk or not, are never named, and the list is never empty, since the path git stopped
  at is never one of them. On a path the move changes, one staged with other content than `new`'s, and a tracked
  path whose index entry is `old`'s with a local edit, are in the way whatever the file holds.
- **`tree_with_paths_answered` is q59's form** (ADR 0011). `tree_with_paths_answered(base, from, paths) ->
  Result<Oid, TreeWithPathsAnswerError>`, where `TreeWithPathsAnswerError::{Refused(TreeWithPathsRefusal) |
  Unreadable{message} | Git(GitError)}`: Refused is q59's refusal of the paths, Unreadable an answer from git that
  ccvcslib cannot use or a tree id ccvcslib gave that `Oid::parse` refuses, and Git every other failure, a git
  killed by a signal included. It answers the tree and the refusals its Returns cell in SPEC-gitio-3 gives. It
  replaced `tree_with_paths` and `tree_with_paths_typed`. A caller
  that wants only a `GitError` converts with `From<TreeWithPathsAnswerError> for GitError`: Refused becomes a
  refusal with no args and no code, the refusal's Display text as stderr; Unreadable the same with its message
  alone; Git(e) is e.
- **A git that could not be run.** ccvcslib's Unavailable (no git on an absolute PATH entry, or one ccvcslib
  stopped at its own stuck or total limit) and Stopped (a deadline Wuji never gives) are a `GitError` with no args,
  no code and stderr "git could not be run". `GitError::is_unavailable() -> bool` is true for that error and for
  the one below, so a caller (cli's floor check, SPEC-cli 01) tells them apart without matching the text. A git
  killed from outside is neither (below).
- **Why git could not be run** (ADR 0095, settled on v0.7.3). A git that was found but would not start is
  ccvcslib's Failed with `os_error` set, its message `git could not be started: <program> in <dir>: <error>`, then
  ` (tried <n> times)` when ccvcslib tried more than once. gitio makes it the could-not-be-run error with its
  reason: no args, no code, stderr `git could not be run: <message>`, the message as ccvcslib gives it, unchanged.
  It keeps no args, so the folder rule below adds none; the message names the folder already. A folder git may not
  enter (permission) is this error too, by the same rule. A Failed with no `os_error` (output that could not be
  read among them) stays a failed git, below.
  - `is_unavailable()` is true for a `GitError` with no args and no code whose stderr is the bare text or starts
    with "git could not be run: ". Anything else is false, the bare text with a trailing newline included.
  - `GitError::unavailable_reason(&self) -> Option<&str>` is the text after "git could not be run: " when
    `is_unavailable()` is true and that prefix is there, else None. It reads only those fields and runs no git.
    cli asks it for the floor line's cause and never reads the text itself.
  - Retries are ccvcslib's: on every system but Windows it tries a start refused with EAGAIN, EMFILE or ENFILE
    twice more (after 100 ms, then 400 ms) before it answers. gitio adds none.
- **A git that failed, or was killed** (ADR 0082, on v0.7.0). ccvcslib's Failed becomes a `GitError` with `args` the
  failure's args (as git ran them, a URL's user part already masked by ccvcslib; empty where no git ran) and `code`
  its exit status. Its `stderr` is the failure's Display text: the message, then `git <args> was stopped by signal
  <n>` when git was ended by a signal ccvcslib did not send (the OOM killer, a `kill`). So every caller that shows a
  GitError says which git ran and that a signal ended it. From v0.7.1 the message is masked as the args are, so no
  URL password reaches such a GitError's `args` or `stderr`, with ccvcslib's one limit: a password that itself
  holds `://` is masked only after its last `://`, since no rule tells it apart from two URLs in one argument. Such
  a password is kept whole when it is written percent-encoded (`%3A%2F%2F`). On Windows the signal is never set, and a killed git's
  exit code is `code`. GitError gains no field: every caller already shows the text. One caller decides by the
  signal, cli's floor check (SPEC-cli 01), and it asks gitio rather than reading the text (ADR 0081):
  `GitError::is_killed_by_signal(&self) -> bool` (as built) is true exactly when `code` is None, `args` are not
  empty and `stderr` ends with `git <args joined by one space> was stopped by signal <n>` (`<n>` one or more ASCII
  digits), as the whole of it or after `<message>; `. It reads only those fields and runs no git. On Windows it is
  false, since no signal is set there.
- **A failed git names the folder it ran in** (ADR 0098). ccvcslib runs git with the folder as its working
  directory, so its args never name it. For a call gitio runs in a folder the call names (status_paths and every
  other operation given a folder, reads and writes alike), a `GitError` whose `args` are not empty has `args` that
  begin `-C`, `<folder>`, the folder as the caller gave it, converted as the other args are. Display then reads
  `git -C <folder> <args>: ...`, which can be run again as written. A call run in the `Git`'s own repository folder
  keeps its args as they are. GitError gains no field. What else reads a GitError stays as it is:
  - `stderr` is ccvcslib's text, unchanged, so its `git <args> was stopped by signal <n>` tail has no `-C`.
    `is_killed_by_signal` matches that tail against `args`, or against `args` with a leading `-C`, `<folder>` pair
    left out.
  - An error with no args and no code stays bare, with no args added. That is Unavailable, Stopped, a refusal made before git
    runs, and an answer git gave that ccvcslib or gitio could not read (sparse_list's `not cone mode`, head's `no
    branch headers`, gitio's own `not a revision`). All have the one shape, and gitio cannot tell them apart without
    matching text. So `is_unavailable` and Display's `git: ` form are as before. `signing_failed` reads `stderr` only.
  - NotAWorkingCopy (git ran, exit 128, and found no repository there; ccvcslib gives no args for it) has `args`
    exactly `-C`, `<folder>`, with its code and stderr as before.
  - A step that runs at the working copy's top, not in the folder given, names the top. The move's reading of an
    untracked file that equals `new`'s (files_as_tree, q57, which refuses any folder but the top) gives `-C <top>`.
  - **A folder that is not there.** Before it asks ccvcslib, such a call refuses a folder that is not an existing
    directory: a refusal (no args, no code), stderr `no folder at <folder>`. Without this check, ccvcslib answers
    a missing folder as NotAWorkingCopy (from v0.7.2; Unavailable before), which gitio words as "not a git
    repository", so a gone folder would read as a folder that is not a repository. (cli's floor check runs with no
    folder, SPEC-cli 01, so the refusal never reaches it: cli shows it as any other GitError.) A folder that goes
    in the moment after this check reaches ccvcslib, which finds it as NotAWorkingCopy with `-C <folder>` (before its
    own folder check) or as a start that fails (Failed with `os_error`, its section 29, between that check and git's
    start). For either answer gitio checks the folder once more (ADR 0179). When it is no longer an existing directory,
    the answer is the no-folder refusal above, so `is_no_folder()` holds for a gone folder whichever moment it went.
    When it still stands, the answer is as before: NotAWorkingCopy, or the could-not-be-run error with its reason
    ("Why git could not be run", above).
  - **`GitError::is_no_folder() -> Option<&Path>`** (ADR 0179): the folder, when the error is this refusal (no args,
    no code, stderr `no folder at <folder>`), else None. It reads only those fields and runs no git. cli asks it, as
    it asks `is_unavailable()`, and never reads the text.
  - **`GitError::no_folder(folder: &Path) -> GitError`** builds this refusal, public in wuji-types beside the
    predicate. Every implementation of the git traits that makes it (gitio, git-memory) builds it through this one
    constructor and never by hand, so its shape cannot drift and `is_no_folder()` holds for each.
  - The refusal is a Wuji folder's. Two conversions run against the repository with no folder in scope, a tree
    entry's read (git_tree_entry_typed) and tree_with_paths' answer. When the repository itself goes, they keep
    their own answers: the repository is gone, not a folder, and no verb's folder-gone answer is owed for it.
  - `worktree_remove` (q67) is not such a call for the worktree it removes. It runs in the repository folder, and
    git and gitio remove a linked worktree whose folder is gone, without force, by dropping its entry (the folder
    contract case worktree_remove_of_a_gone_folder_drops_its_entry; SPEC-folders' teardown relies on it).
  - The scope is these calls alone. A call given no folder runs in the `Git`'s repository folder, whose path the
    caller holds, and its errors are as before.
- **`Git` is the repository folder only.** `program` and `env` are gone. ccvcslib runs the first `git` file on the
  absolute entries of `PATH`, and keeps running that file while it exists, in every thread of the process (its
  `git_program.rs`). It takes no environment from its caller except the one operation label (q72, below). So a git
  shim cannot be given to one call or one test thread. A test that needs one (a kill at the Nth ref update, an old
  git) runs Wuji as a child process with the shim first on `PATH`.
  With the two fields gone, a test that set them does not compile, so none passes without its shim.
- **Where ccvcslib's answer differs** from a Returns cell below, ccvcslib's governs and the caller adapts. Known:
  `write_blob_paths` (q63) refuses a path the tree lacks with nothing written, and with no paths writes nothing and
  succeeds; a deletion pushed (q69) names the
  remote's expected id (`At(id)`); `changed_files` (q2) answers a path that is not UTF-8 with U+FFFD in place of
  each byte that is not. Such a path names no file in the folder, so the size cap and the formatter pass over that
  file (it is saved whatever its size), and an overlap report names it with U+FFFD. A hook refusal (q74) carries
  one output and the hook's exit code (below). Also known (ADR 0007):
  - `replay` takes the tip as a full ref name (q56's `tip_ref`). `replay_available` (q56 `can_replay`) is true for
    any git with a `replay` command, whose moves ccvcslib reads with or without `--ref-action`, and every git at or
    above the 2.46.0 floor has one. A git that exits 129 to `replay -h` without printing replay's usage has none:
    q56 answers it as a failure with exit 129, and `replay_available` reads that as false.
  - `commit_info` (q39) re-encodes the message of a commit that names another encoding to UTF-8, and reads its
    person lines as git's reader does, so a line with no date gives an empty date.
  - A path that is not UTF-8 fails as a Git failure, with no ref moved: in `merge_tree` (q55), `index_tree` (q58),
    `tree_with_paths_answered` (q59), `write_blob_paths` (q63), `worktree_add` (q64) and `worktree_remove` (q67),
    and a `core.hooksPath` that is not UTF-8 in `hooks_path` (q47). Only a Linux repository can hold one: file names
    on macOS (APFS) and Windows are Unicode.
  - `worktree_list` (q38) reads a worktree path that is not UTF-8 with U+FFFD in place of each byte that is not,
    and cuts a path holding a line break at the break (ADR 0011).
  - `worktree_add` (q64) refuses a folder whose parent does not exist, where git makes it, and an existing empty
    folder, which git uses. gitio's `worktree_add` makes the missing parent folders first and sets an existing empty
    folder aside, putting it back empty when q64 fails, then asks q64, so its callers see git's behaviour (ADR 0008,
    ADR 0011). It takes a relative folder from the repository folder, as `worktree_remove` (q67) does.
  - A name starting with `-` is refused by `worktree_add` (q64) and `sparse_set`, `sparse_add` (q66). q64's branch
    is a full ref Wuji names and its folder an absolute path, so Wuji never meets it; q66's folders come from
    the team's config, and one starting with `-` is a Git failure naming it.
  - `update_refs` (q52) refuses, before git runs, a delete that expects the ref absent (a move that changes
    nothing) as a Git failure. Undo and restore leave such a move out.
  - `set_index` (q61), `folder_move_with_receipts` (q62), `write_blob_paths` (q63) and `commit_with_hooks` (q74) take any id
    git's read-tree takes: a commit, an annotated tag or a tree. Those four questions refuse an id that is not a
    tree's, so gitio first peels the id to its tree with q59 (the id as base and from, no paths), then asks. An id
    that names no object, or a blob's, is a Git failure (ADR 0013).
  - `tree_of(commit: &Oid) -> Result<Oid, GitError>` (as built) is that peel on its own: the tree of a commit, an
    annotated tag or a tree id, and a Git failure for a blob's id or one that names no object. It reads only the
    tree, never a message, author or committer, so a commit whose message or person lines are not UTF-8, which
    `commit_info` (q39) refuses, still answers its tree. A gone folder's snapshot compare reads its trees with it
    (SPEC-folders WO-folders-5 and WO-folders-8). A folderless attempt is no longer compared (ADR 0084).
  - `hooks_path_setting() -> Result<Option<HooksPathSetting>, GitError>` (ADR 0086): core.hooksPath as git uses it
    in the repository, with where it is set: None when unset; else `HooksPathSetting { value, scope, origin }`,
    `value` as written (empty included), `scope` the scope of the file that sets it (`ConfigScope`: `System`,
    `Global`, `Local`, `Worktree`; an included file takes the scope of the file that includes it), and `origin`
    the absolute path of that file (`PathBuf`). It is the value git uses, the last it reads, so a value in the
    repository's own config over a global one answers `Local`. It asks ccvcslib's question 92, `config_origin(dir,
    "core.hooksPath")` (v0.7.3), and converts its `ConfigSetting`; None when no file sets it. An empty
    `core.hooksPath` answers `value` `""`, which land's guard check refuses as it refuses every value it does not
    pass (SPEC-land 06, ADR 0013). land's guard check and guard_status read it; `hooks_path_configured` (q47's
    `configured`), which they read before, is gone.
  - `ConfigScope::word(&self) -> &'static str`: `system`, `global`, `local` or `worktree`, the word cli prints for
    a scope (SPEC-cli 06). It lives with the type in gitio, so no caller spells it.
- **The op label.** An op's ref moves and its pushes carry ccvcslib's operation label (q72) `WUJI_OP=<op id>` on
  q52 and q69, through gitio's `update_refs_labelled` and `push_labelled` (`update_refs` is the same with no
  label). A folder's branch attach (q53) carries no label: the guard checks only the origin and integration
  branches, never HEAD.
- **An atomic push** (ADR 0031). `push_labelled`'s request takes `atomic`: true pushes
  every ref in `refs` or none, as `git push --atomic` does, through ccvcslib's atomic push (q69a, which takes
  `label: Option<&OperationLabel>` from v0.6.0) carrying the q72 label as q69 does (ADR 0036).
  One ref refused is every ref refused, and each
  ref's outcome says so. A remote that does not take atomic pushes is a Git failure naming that, never a push of
  the refs one by one. publish no longer carries evidence refs (ADR 0191), so no caller in Wuji needs `atomic` true;
  it stays only while a caller uses it, and code no caller uses is removed (global rule 1). The guard hook reads the label as before. The guard hook's own git calls take no slot,
  since ccvcslib marks the git it starts (`CCVCSLIB_IN_GIT`), so a guarded write cannot deadlock on the cap.
- **`object_bytes` reads stored objects** (ADR 0031). Its first caller, `evidence_for`, is gone (ADR 0191): it stays
  only while another caller uses it.
  `object_bytes(ids: &[Oid]) -> Result<Vec<Vec<u8>>, GitError>` asks q14 `stored_contents`. Returns: the bytes of
  each id's stored object, in the order given, a repeated id answered each time; no ids is an empty answer and
  runs nothing; an id with no stored object is a GitError (git's message as its stderr) and fails the whole call,
  so a caller that must tell one unreadable object from the rest asks once per object. Tests: a ZIT
  (`tests/typed/object_bytes.rs`): bytes that are not UTF-8 come back exactly; order and repeats are kept; an
  empty list is empty; an absent id is a GitError. No ZUT: it converts nothing of its own (errors through
  `From<VcsError>`).
- **`write_blob` and `tree_of_files` write objects** (ADR 0037). Their first caller, `record_evidence`, is gone (ADR
  0191): each stays only while another caller uses it. Both write objects only: no ref moves, and the folder's own index and files are untouched.
  - `write_blob(bytes: &[u8]) -> Result<Oid, GitError>` asks q76 `write_blob`. Returns: the id of a blob holding
    `bytes` exactly as given, with no filter, attribute or line-ending conversion; empty bytes are the empty blob.
  - `tree_of_files(files: &[(String, Oid)]) -> Result<Oid, GitError>` asks q77 `tree_of_entries`, each pair a
    plain file (q77's `File` kind) at that path with that blob, folders made from the paths' parts. Returns: the
    id of the tree holding exactly those files; no files is the empty tree. A path q77 refuses (empty, a NUL, a
    leading or trailing `/`, an empty, `.` or `..` part, given twice, or also another file's folder) is a GitError
    naming it, before git runs; a blob the store lacks is a GitError with git's message. It takes plain files only,
    since an evidence record holds nothing else; a caller that needs another kind asks the designer.
  - Tests: ZITs (`tests/typed/write_blob.rs`, `tests/typed/tree_of_files.rs`): bytes with a NUL, CR LF and no
    final line feed read back the same through `object_bytes`; empty bytes give the empty blob; `evidence.json` and
    an `attachment` under a folder read back through `tree_entry` with their blob ids; no files give the empty
    tree; a refused path and an absent blob are GitErrors; the folder's index is byte-equal after each. No ZUT:
    neither converts anything of its own beyond naming q77's `File` kind (errors through `From<VcsError>`).
- **`tree_with_blobs` replaces files' contents in a tree** (ADR 0049; for SPEC-join WO-join-10's absorb).
  `tree_with_blobs(base: &Oid, blobs: &[(String, Oid)]) -> Result<Oid, GitError>`: `base`'s tree (a tree or commit
  id) with each path's entry pointing at that blob, each keeping the kind `base` holds there, a file or an
  executable file. It asks q46 `tree_entry` for each path's kind, q77 `tree_of_entries` for a tree of those entries
  with those kinds, then q59 `tree_with_paths` (base, that tree, the paths). Writes objects only: no ref moves, and
  the folder's own index and files are untouched.
  - **`tree_entry_kind(tree: &Oid, path: &Path) -> Result<Option<TreeEntryKind>, GitError>`**, beside it: the kind
    q46 answers for the entry at `path`, None when it is absent. `TreeEntryKind {File,
    ExecutableFile, Link, NestedRepository, Folder}`, one for one ccvcslib's RevisionEntryKind (modes 100644,
    100755, 120000, 160000, 040000). path_kind and tree_entry_typed are unchanged; this read tells an executable
    file and a link from a file, which they do not. q46's refusals are its GitErrors, as tree_entry's are.
  - Refused, a GitError naming the path, before anything is written: a path `base` lacks, or holds as a link, a
    folder or a nested repository; a path given twice. No paths: `base`'s tree. A blob the store lacks is a
    GitError with git's message.
  - Tests: ZITs (`tests/typed/tree_with_blobs.rs`): a file and an executable file each take the new blob and keep
    their kind, read back through q46; every other entry is unchanged; each refusal; no paths; the folder's index is
    byte-equal after; tree_entry_kind (`tests/typed/tree_entry_kind.rs`) answers each of the five kinds, and None
    for an absent path. ZUT: the kind chosen for each answer of q46, and its conversion, as data.
- **The version.** `version()` becomes q71 `system_version`, and its `meets_write_floor` is the floor check. cli
  still checks once per run as SPEC-cli 01 says: before any verb that runs git, and exit 3 under 2.46.0.
- **The two runs outside gitio move in.** folders' `make/attach_head.rs` asks q53 `put_on_branch`, and land's
  guard check reads q92 `config_origin` through `hooks_path_setting`, each through a gitio operation. After this,
  no crate but gitio names ccvcslib, and no production code starts `git`.
- **ccwuji disk's object quarantine goes.** ccvcslib clears an inherited `GIT_OBJECT_DIRECTORY`, so `ccwuji disk`'s
  joined check (q57) writes the folder's blobs into the repository's store, as `ccwuji status`'s check already does.
  They are the blobs a save would write; those no ref reaches, git prunes.
- **The commit hooks ask q74 `commit_with_hooks`** (ADR 0006). gitio's
  `commit_hooks` and the runner pieces it kept are gone; gitio's `commit_with_hooks` asks q74 and answers as "Commit
  hooks" below says. ccvcslib runs pre-commit and commit-msg with `git hook run` on a private index holding the
  tree, then makes the commit with `commit-tree`, touching no working folder and moving no ref. Wuji's hooked
  commits keep their shape: built from a tree with chosen parents (outside any working copy for a squash), their
  refs moved through the op log with the intent written first, a zone or integration folder's other staged entries
  kept.
- **`snapshot_tree_excluding` asks q57 `files_as_tree`** (ADR 0006; the name as built, ADR 0007). q57 leaves its
  excludes out while adding, so nothing under an excluded path is read or hashed, and every entry the base holds
  under one stays as the base has it. gitio's `snapshot_tree_excluding(base, excludes: &[Exclude])`, run with the
  `Git` of the folder's top, answers the tree's id with the folder's own index untouched. It replaced `snapshot_tree`.
  In a partial (cone) folder (v0.6.0, ADR 0036): every entry of the base outside the cone keeps the base's value, on
  disk or not, never taken as deleted or changed; a new file outside the cone is taken and reaches save's check; and the
  answer is never a failure for a path outside the cone. So a new file outside a request folder's cone reaches save's
  check, which refuses it as outside the request's paths (SPEC-cli 02, exit 3).
  It takes gitio's own `Exclude`, converted to q57's:
  - `Folder(name)`: a folder of that name (one or more path parts, such as `build/out`), at the top and at any
    depth, with everything under it;
  - `Path(path)`: one exact path from the top, never the files under a folder of that name, so a refused file that
    replaced a folder the base holds does not bring that folder's old files back.

  Both are literal: no character in them is a pattern. snapshot passes `Folder` for `target`, `node_modules`,
  `.build` and each name in its caller's list, and `Path` for each file refused for its size; its pathspec forms
  (`<d>/`, `*/<d>/*`, `:\<path>`) go. An exclude q57 refuses (an empty, `.` or `..` part, a leading or trailing
  `/`, a NUL) is a Git failure naming it.
- **`worktree_list` derives what q38 does not answer** (ADR 0004). q38 gives each working copy's root, revision
  and branch. gitio's `Worktree` keeps its fields:
  - `prunable` is true when the root no longer exists on disk, as std's `Path::exists` judges it: a link at the
    root is followed, so a link to some other folder counts as there; a root that cannot be read, such as one
    whose parent is now a plain file, counts as gone. This is Wuji's own judgement, not git's: git judges by the
    `.git` file at the recorded path and calls the link case prunable. Nothing in Wuji reads git's verdict, and
    git never prunes a Wuji folder on absence alone (SPEC-folders WO-folders-8) (Coord-gitio #23192);
  - `bare` is true for the entry that is the shared store itself, with no working copy (q7, q8, q34);
  - `detached` is true when there is no branch;
  - `head` is None when q38 gives no revision, and also when it gives git's null id, forty (or, in a sha256
    repository, sixty-four) zeros: a working copy whose HEAD is unborn or names a branch that does not exist. So no
    caller ever sees an all-zero Oid from worktree_list, and folders and cli keep no zero check of their own on it
    (Orc #19281);
  - `admin_dir` (ADR 0046, for SPEC-folders WO-folders-8) is the entry's folder under `<common>/worktrees/`, where
    git keeps its `gitdir` and `locked` files and Wuji its folder record, answered whether the root is there or
    not. It is the folder whose `gitdir` file, read as git reads it and less its trailing `/.git`, is the root
    exactly as git printed it (before the Windows slash conversion, as `prunable` is judged). git derives each
    listed root from that same file, so the text match is exact. An absolute `gitdir` is read as written. A
    relative one (`worktree.useRelativePaths`, git 2.48 and later) is joined to its admin folder and real-pathed
    as git does it: symlinks resolved in the longest part that exists, the missing rest kept as written (a
    lexical join would miss a root whose path gained a symlink after it was made). None for the main working copy,
    and for an entry no such folder names.
  The callers skip bare and prunable entries because those folders cannot be used, and these answers serve that.
  `locked` is dropped, since no caller reads it. `Worktree` derives `Default`, so a caller or test builds one
  naming only the fields it reads.
- **Test fixtures** (testkit and each crate's test helpers) keep running git directly to build throwaway
  repositories. They do it through their own helper, not gitio.

| gitio operation | ccvcslib question |
|---|---|
| rev_parse | 1 `resolve_revision` |
| common_dir, toplevel, git_dir | 7 `shared_store`, 8 `working_copy_root`, 34 `own_store` |
| read_ref, list_refs, check_ref_format | 31 `ref_value`, 32 `refs_under`, 33 `is_valid_ref_name` |
| head | 35 `checked_out` |
| update_refs | 52 `move_refs` |
| merge_tree | 55 `merge_trees` |
| commit_tree | 90 `commit_tree_signed_if_configured` (v0.7.3; 54 `commit_tree` before it, ADR 0093) |
| object_bytes | 14 `stored_contents` |
| write_blob, tree_of_files | 76 `write_blob`, 77 `tree_of_entries` |
| tree_with_blobs | 46 `tree_entry`, 77 `tree_of_entries`, 59 `tree_with_paths` |
| tree_entry_kind | 46 `tree_entry` (its kind) |
| tree_of | 59 `tree_with_paths`, with no paths (the peel, above) |
| commit_info, rev_list, first_parent_list | 39 `commit_details`, 40 `commits_between`, 41 `first_parent_line` |
| merge_base, is_ancestor | 42 `merge_base`, 43 `is_ancestor` |
| patch_id | 44 `change_identity` |
| range_diff_ranges | 45 `series_comparison` |
| changed_files | 2 `changed_between` |
| tree_entry, path_kind | 46 `tree_entry` |
| status_paths | 36 `working_copy_changes` |
| nested_pins | 20 `nested_repository_pins`: each nested repository the folder's index records, its path from the top and the commit it pins (SPEC-folders WO-folders-8 "Set aside", ADR 0069) |
| sparse_list; sparse_set, sparse_add | 37 `partial_paths`; 66 `choose_paths`, `add_paths` |
| is_sparse; sparse_off | 79 `is_sparse`; 85 (below, "A whole folder", ADR 0054) |
| worktree_list | 38 `sibling_working_copies`, with bare, prunable and detached derived (above) |
| worktree_add, worktree_fill, worktree_remove | 64 `make_empty_working_copy`, 65 `fill_working_copy`, 67 `remove_working_copy` |
| index_tree, tree_with_paths_answered | 58 `index_as_tree`, 59 `tree_with_paths` |
| snapshot_tree_excluding | 57 `files_as_tree` |
| set_index, folder_move_with_receipts, write_blob_paths | 61 `set_index`, 62 `move_working_copy`, 63 `write_paths_from`, each after 59 `tree_with_paths` with no paths (the peel, above); folder_move_with_receipts, when q62 refuses, also 58 `index_as_tree`, 8 `working_copy_root`, 57 `files_as_tree`, 2 `changed_between` and 46 `tree_entry` (the candidates, and the paths a refusal leaves out); with candidates, 59 and 61, then 62 again, and 61 once more when it refuses (ADR 0067); a receipt or removal candidate's file is deleted by gitio itself, with no question, before that 61 (ADR 0089, ADR 0104) |
| replay, replay_available | 56 `replay_onto`, `can_replay` |
| trailers, with_trailers | 48 `message_trailers`, 60 `message_with_trailers` |
| hooks_path | 47 `hooks_folder` (its `folder`) |
| hooks_path_setting | 92 `config_origin` (v0.7.3, ADR 0086) |
| config_setting | 92 `config_origin` (ADR 0108); hooks_path_setting is config_setting("core.hooksPath") |
| ls_remote, remote_push_urls | 49 `remote_refs`, `remote_push_urls` |
| fetch_ref, push_labelled | 68 `fetch_ref`, 69 `push_refs` |
| disk_usage_only, output_chars | 50 `bytes_only_reached_by`, 51 `listing_size` |
| maintenance | 70 `pack_store` |
| version | 71 `system_version` |
| folders' attach_head | 53 `put_on_branch` |
| commit_with_hooks | 91 `commit_with_hooks_signed_if_configured` (v0.7.3; 74 `commit_with_hooks` before it, ADR 0093), after 59 `tree_with_paths` with no paths (the peel, above) |

- **A whole folder** (ADR 0054; SPEC-folders WO-folders-1, "`.` is the whole tree"). `is_sparse(folder) -> Result<bool,
  GitError>` asks q79. `sparse_off(folder) -> Result<(), GitError>` asks q85. It makes a working copy whole, as
  `git sparse-checkout disable` does. On git 2.56 that writes the files the cone left out, keeps a local edit, a
  deleted file and an untracked file where they stand, and changes nothing on a copy that is already whole. A copy
  with no index yet (q64) is filled whole, and a repeat after an interrupted run finishes it. The pinned ccvcslib
  carries both questions.

- **Tests for step 2.** ZUTs of gitio's conversions, on ccvcslib answers built in the test. gitio's ZITs that
  prove git's behaviour go when the operation moves: ccvcslib's own tests (`tests/vcs`) now prove it. The callers'
  tests in folders, snapshot, join, land and cli stay, and prove Wuji works on ccvcslib. An operation added since
  is the same: it is owed its conversion's ZUT, and a gitio ZIT against real git only for what the question's
  contract promises and ccvcslib's tests do not yet prove. That ZIT goes as superseded once they do (nested_pins':
  several pins in order, none, and nothing written, beside q20's one pin from a sub-folder).

## Step 3: paths on Windows (ADR 0026)
- **`git_path(path: &Path) -> PathBuf`**: the form of a canonical path that git accepts as an argument. On Windows
  std's canonicalize answers verbatim paths, which git refuses, so `\\?\C:\x` becomes `C:\x` and
  `\\?\UNC\server\share\x` becomes `\\server\share\x`. Every other path comes back unchanged: a
  `\\?\Volume{GUID}\...` path and one that is not valid UTF-8 included. On other platforms it is the identity.
- **`path_text(path: &Path) -> Result<String, GitError>`**, public (snapshot uses it in place of its own copy):
  gitio's form of a path for git and ccvcslib, the path's UTF-8 text with each `MAIN_SEPARATOR` written as `/`. On
  Windows that is each `\`; elsewhere the text is unchanged, since a backslash there is an ordinary name character.
  Nothing else is normalised: a `.` part and a trailing separator are kept (`a/./b` stays `a/./b`, `a/` stays
  `a/`), so ccvcslib's tree-path check refuses them as NotAsStored. A path that is not UTF-8 is refused as
  `GitError::refusal` (no args, no code, stderr `not a UTF-8 path: <path:?>`), the Git failure the Step 2 list
  names. Tests: unit tests of the conversion and the refusal, pure, in `path_text_tests.rs`.
- **`realpath_forgiving(path: &Path) -> PathBuf`**, public (ADR 0046; cli's `folder remove` uses it to find a gone
  or unreachable folder's worktree entry, SPEC-folders WO-folders-8 "Which folder", in place of its own copy):
  `path` as git's strbuf_realpath_forgiving answers it, the way git resolves a relative `gitdir` (`admin_dir`
  above). The longest prefix that exists is canonicalized (symlinks and `..` resolved there), and the components
  past it, which do not exist, are appended as written. The answer is in git's form (`git_path`). A path no prefix
  of which can be canonicalized comes back as given. Either way, on Windows a UTF-8 answer has a forward slash for
  each backslash, as git prints paths. It never fails. It reads the disk, so its tests are ZITs:
  `tests/typed/realpath_forgiving.rs`, and `worktree_list`'s relative-gitdir case in `tests/typed/worktrees.rs`.
  In wave 3 (SPEC-api, wuji-types) the walk moves to wuji-types with the canonicalize as an argument; gitio calls
  it with std's canonicalize for its own uses and this public function goes, folders and cli calling
  FileSystem::realpath_forgiving instead. `tests/typed/realpath_forgiving.rs` goes with it, its cases now
  wuji-types zuts and file_system contract cases; worktree_list's relative-gitdir case stays.
- **Every canonical path goes through it** before it is handed to git or compared with a path git gave. `common_dir`
  answers its canonicalized store through `git_path`, so it compares equal to `git_dir`'s answer for the main
  worktree.
- **Folder paths in Windows' form.** On Windows each folder path gitio reads from git is answered with a backslash
  for each forward slash, as `common_dir` already is: `toplevel`, `git_dir`, a `worktree_list` entry's path and
  its `admin_dir`, and `hooks_path`. A path inside the repository (`changed_files`, `status_paths`, a tree entry)
  keeps git's forward slash; a remote URL stays as git gives it; `hooks_path_setting`'s `value` stays as written in
  the config. Elsewhere the answers are unchanged.
  - A path that is not valid UTF-8 is answered unchanged: no slash in it is converted.
  - A `worktree_list` entry's `prunable` (its folder gone from disk) is judged on the path as git printed it,
    before the conversion, not on the converted one.
- **Tests.** ZUTs of `git_path` and of the slash conversion, written to hold on every platform (SPEC-platforms
  "Portable by design").

The sections below describe each operation as built before step 2. Their Returns still govern gitio's answers.
Their git commands and runner rules now say how ccvcslib answers, and gitio no longer carries them.

## WO-gitio-1: the runner
- `Git` value: path to the git binary (default `git` on PATH), the repository dir (passed as `-C`), extra env.
- `run(args, opts) -> Output{status, stdout: Vec<u8>, stderr}`; opts: stdin bytes, extra env (e.g. `GIT_INDEX_FILE`),
  cwd override. Never a shell; args as a list.
- Every run: clears inherited `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, `GIT_PREFIX`, `GIT_OBJECT_DIRECTORY`,
  `GIT_ALTERNATE_OBJECT_DIRECTORIES`, `GIT_NOGLOB_PATHSPECS`, `GIT_LITERAL_PATHSPECS`, `GIT_GLOB_PATHSPECS`,
  `GIT_ICASE_PATHSPECS` (WO-gitio-4) unless the caller sets them (Wuji runs inside git hooks, which set them);
  sets `LC_ALL=C`, `GIT_TERMINAL_PROMPT=0`, `GIT_OPTIONAL_LOCKS=0` for read commands. This list is gitio's runner
  before step 2. Since step 2, ccvcslib removes inherited git variables by its own list (its section 6) on every
  run, whether or not Wuji's caller set them.
- `GitError{args, code, stderr}`: one error type; a non-zero exit is an error unless the caller says which codes
  are answers (merge-tree's 1 is an answer, not an error).
- `Oid`: validated hex id, 40 (sha1) or 64 (sha256) chars.
- `version()` parsed to (major, minor, patch). Minimum 2.46.0 (was 2.40, which a real 2.40.1
  disproved): the highest version a shipped path assumes. `merge-tree` with `--attr-source` works from 2.43 (2.42.0
  crashes on it), `replay` with it from 2.44, and 2.46.0 is the first git that sends a symref write to the
  reference-transaction hook (as `ref:<target>`, which land's guard reads; 2.45.x sends none). Proved by building
  2.40.1, 2.42.0, 2.43.7, 2.44.0, 2.45.0, 2.45.4, 2.46.0 and 2.56.0 (WO-gitio-git-floor). Under it, a refusal naming
  the git found and the floor; cli calls it once per run (SPEC-cli 01, Folder context). This Mac has 2.54.0.

## WO-gitio-2: typed operations (each a thin wrapper and a pure parser)
| Operation | git | Returns |
|---|---|---|
| rev_parse | `rev-parse --verify -q <rev>^{commit}` | Option<Oid> |
| common_dir / toplevel | `rev-parse --path-format=absolute --git-common-dir`, `--show-toplevel` | absolute paths |
| list_refs | `for-each-ref --format=%(objectname) %(refname) <prefix>` | Vec<(Oid, refname)> |
| update_refs | `update-ref --stdin -z` with `start`/`update <ref> <new> <old>`/`prepare`/`commit` | ok, or which ref was not at its expected value |
| merge_tree | `--attr-source=<commit> merge-tree --write-tree -z --name-only [--merge-base=<b>] --end-of-options <a> <b>` | Clean(tree) or Conflicted(tree, files); files may name a path absent from the tree (rename/rename) |
| commit_tree | `commit-tree <tree> -p <p>... ` message on stdin; author/committer via env | Oid |
| set_index(tree) | `read-tree <tree>` into the index named (the worktree's own, or a temp one via `GIT_INDEX_FILE`), then `sparse-checkout reapply` when `core.sparseCheckout` is true; bare: read-tree only | ok; working files untouched |
| worktree_add / list / remove | `worktree add --no-checkout -b`/`--detach`, `worktree list --porcelain -z`, `worktree remove` | paths, heads |
| sparse_set | `sparse-checkout set --cone <paths>` then `checkout` in that folder | ok |
| replay | `--attr-source=<commit> replay --ref-action=print --onto <new> <old>..<tip>` (the caller gives the attribute source; WO-gitio-6), plus `replay_available()` probe: false on a git without `--ref-action` (newer than the floor), and join's fallback runs | the update-ref lines, parsed |
| range_diff_ranges(base1, tip1, base2, tip2) | `range-diff --no-color <base1>..<tip1> <base2>..<tip2>` (two ranges with their own bases; WO-gitio-15) | text |
| trailers | `interpret-trailers --no-divider --parse` / `--trailer k=v` | Vec<(key, value)> / message |
| changed_files | `diff --name-only -z --no-renames <a> <b> --` | Vec<path> |
| merge_attr(source, paths) (ADR 0080) | `check-attr --source=<commit> -z merge -- <paths>` | Vec<(path, Option<value>)>: None for unspecified or unset |
- **The git column is a short form.** The argv git runs is ccvcslib's at the pin, which puts `--end-of-options` before
  the revision arguments where its question says so (merge_tree above). A GitError's `args` holds that argv as ccvcslib ran it, so where the two differ, ccvcslib's question
  is right and this table is the summary.
- **Pinned on real git** (gitio's own tests; none is a contract case, since git-memory answers these differently):
  changed_files given a commit id the repository lacks answers git's failure as a GitError with code 128 and git's
  stderr. merge_tree's Conflicted tree holds, at each conflicted path, git's conflict markers with both sides' lines,
  which join reads. merge_tree merges edits to different lines of one file clean, as git does.
- **A conflict with no path is a Git failure** (ADR 0152). When q55 answers Conflicted but names no conflicted path,
  merge_tree answers a GitError, never Clean and never Conflicted with no files: `args` as for the merge, `code`
  Some(1), and stderr `git reported a merge conflict but named no conflicted path`. Git found a conflict it did not
  name, so a clean answer could drop content and a pathless conflict gives resolve nothing to fix. The union rule's
  "no conflicted path left" (below) counts only paths git named and the unions then resolved. The conversion's own
  zut pins the case, since real git gives no way to cause it.
- **Merge rules** (as built, WO-gitio-wz2). The rules a Git merges with are its own: `MergeRules
  {union_tables: BTreeMap<String, String>}` (gitio's until wave 5 moves it to wuji-types, SPEC-api, ADR 0147;
  `Git::with_merge_rules` stays a public constructor), a path mapped to the name of the TOML array of tables to unite there
  (SPEC-cli 01's `merge.union_tables`). `Git::new` starts with empty rules; `Git::with_merge_rules(rules)` replaces
  them, and cli passes the config's. `MergeRules::diagnostics()` answers one `<path>: <why>` line for each union
  refused, gathered across the Git's clones. Two rules are equal when their union_tables are; the diagnostics are
  not compared. With empty rules merge_tree answers as git does.
- **Configured TOML unions**. `Git::merge_tree` applies `merge.union_tables` (SPEC-cli 01) to conflicted
  regular files only: a listed path is united only when it is a file, or an executable file, of the same kind on
  ours, theirs and the merged tree, and absent or a file on the base. Read both sides and the explicit merge base,
  or the computed common ancestor when no base was supplied; with neither, the path stays conflicted. A refused
  union keeps the path conflicted and adds its diagnostic. With no conflicted path left the answer is Clean. An absent base file has zero tables. Keep the common header and emit each string
  `id` once, first in base order for ids still present, then ours-only or shared additions in our order,
  then remaining additions in their order. Retain a table present on either side. For two versions of one
  id, take identical text once or take the side that changed from the base. Ignore surrounding whitespace
  when comparing tables. Preserve the chosen TOML text and validate the result before writing its blob.
  Divergent edits or additions to one id keep the real path conflicted and identify the id in the report.
  Incompatible headers, invalid TOML, missing or duplicate ids, unrelated trailing sections and structural
  conflicts stay unresolved. Only resolved paths leave the conflict list. No working copy or ref changes.
- **Keeping the current side for lock files** (ADR 0080). merge_tree and replay each gain a form that runs git with
  `-c merge.wuji-regenerate.driver=true -c merge.mortar-regenerate.driver=true` before the subcommand. Every other
  argument and answer is unchanged, and the forms without it stay. Only join's request merges call these forms
  (SPEC-join WO-join-5). The config is given per run and never written. Both forms and merge_attr are asks to
  team-ccvcslib, as other new git questions are (ADR 0003). gitio pins the ccvcslib tag that answers them, and
  join builds on them after that pin.
- Every operation passes `--end-of-options` before caller-supplied revisions and `--` before paths, so no argument
  is read as an option. Where this column and Returns differ, Returns governs; flags that make it true are in scope.
- The replay fallback (merge-tree + commit-tree per commit) is join's, not gitio's.
- gitio never decides policy: no ref names, no expected-value choices of its own.
- **Merge attributes** (ADR 0052). merge_tree and replay pass `--attr-source=<commit>` and shut out no attribute
  file, so git reads every one it always reads, in its own order (gitattributes(5)), lowest first: the system file,
  the user's file (`core.attributesFile`), the `.gitattributes` files of `<commit>`'s tree in place of the folder's,
  and the repository's `info/attributes`, which wins over them all. `info/attributes` is read from the common
  directory, so the main folder and every linked one read the same file, and a rule written only there (codeteam's
  install writes `merge=union` there for its logs) holds for every merge Wuji makes. Wherever a spec says merge
  attributes come from a commit, they are read this way.

## The trait methods' rows (SPEC-api, ADR 0107)
Every wuji-api trait method has a Returns row: in WO-gitio-2's table above, in SPEC-gitio-3's table, or here. SPEC-api's
contract suites take one case from each row (Coord-gitio #15726, Orc #15727).
- **Errors every row shares are not repeated.** A git that failed, was killed or could not be run is the GitError
  that "A git that could not be run", "Why git could not be run" and "A git that failed, or was killed" give. For a
  call given a folder, a failed git's args begin `-C <folder>` ("A failed git names the folder it ran in"). Each row
  names only the method's own errors.
- An answer ccvcslib decides is its contract's at the pinned commit (Step 2); a row says it as Wuji's callers meet it.

### GitRepo

| Operation | git | Returns |
|---|---|---|
| repo() | none: reads gitio's own field | Wave 1 adds it (SPEC-api); the public field `repo` stays beside it. `&Path`: the folder each call works in, as it was given to `Git::new`, unchanged. Runs nothing. Never an error, and no absent case. |
| at(folder) | none: makes a handle, as `Git::new` does | Wave 1 adds it (SPEC-api). `Self`: a handle of the same kind on `folder`, as `Git::new(folder)` gives. The folder is stored as given; nothing is run or checked, so a folder that is not there or is no repository is found by the first call made on the handle. Never an error. `where Self: Sized` (SPEC-api, "Object safety"). |
| hooks_path() | q47 `hooks_folder` (its `folder`) | `Result<PathBuf, GitError>`: the absolute folder git runs this repository's hooks from. That is the shared store's `hooks`, unless `core.hooksPath` sets one; a relative value is resolved against the top of the working copy `repo` is in (bare: its store). There is no absent case: with `core.hooksPath` unset the answer is the default folder. On Windows a backslash for each forward slash ("Folder paths in Windows' form"). A `core.hooksPath` that is not UTF-8 is an Err(GitError) (Step 2, "A path that is not UTF-8"). |
| hooks_path_setting() | q92 `config_origin`, asked for `core.hooksPath` | `Result<Option<HooksPathSetting>, GitError>`, as Step 2's `hooks_path_setting` line says. None when no file sets it. Some(`HooksPathSetting { value, scope, origin }`) otherwise: `value` as written, empty included; `scope` one of `ConfigScope::{System, Global, Local, Worktree}`; `origin` the absolute path of the file that sets it. It is the value git uses, the last it reads. Any failure of q92 is an Err(GitError). |
| config_setting(key) | q92 `config_origin`, asked for `key` | As "Who commits" says (ADR 0108): `Result<Option<ConfigSetting>, GitError>`. None when no file sets `key`. Some(`ConfigSetting { value, scope, origin }`) otherwise, HooksPathSetting's shape with the same meanings. `hooks_path_setting()` is `config_setting("core.hooksPath")`. By q92's contract, a key that starts with `-` or holds a NUL or a line break is an Err before git runs ("not a config key"); a key git refuses (one with no section) is an Err with git's words. |
| version() | q71 `system_version` | `Result<Version, GitError>`, as "The version" says. Ok(`Version { major, minor, patch }`): the installed git's release, when q71's `meets_write_floor` is true. Under the floor: a refusal (no args, no code), stderr `git <major>.<minor>.<patch> found; ccwuji needs git 2.46 or newer`. A release text `Version::parse` refuses (a suffix on a number, such as `2.47.0-rc1`) is parse's refusal naming the text, whether or not the floor is met, since it is read first. A version q71 cannot read is an Err(GitError). No absent case. |
| output_chars(folder, query) | q51 `listing_size` in `folder`, after q1 `resolve_revision` in `folder` for each revision the query names | `Result<u64, GitError>`: how many characters git writes for `query` run in `folder`. A character is each byte that is not a UTF-8 continuation byte. `query` is a `BaselineQuery`: `LogPatches { range, paths }`, `Diff { a, b, paths }`, `DiffHead { paths }` or `Status { paths }`. Refused before any git runs (no args, no code): an empty folder path or one holding a NUL; a folder that is not there (`no folder at <folder>`); a LogPatches range that is not `<base>..<tip>` (no `..`, or a `...`); a revision or range side that is empty or holds `:` or a NUL; a path that is empty or not UTF-8; a Status with any path. A revision that names no commit is a refusal (no args, no code), stderr `not a revision: "<name>"`. Any failure of q51 is an Err(GitError). |

### GitRefs

| Operation | git | Returns |
|---|---|---|
| update_refs_labelled(updates, label) | q52 `move_refs`, with q72's label | `Result<UpdateRefsOutcome, GitError>`. Updated: every ref moved. Stale { refname }: the first ref, in the order given, that was not at its expected value; nothing moved. All move or none does. Each `RefUpdate { refname, new, old }` is read so: an all-zero `new` deletes the ref; `old` None, or all-zero, means the ref must not exist; any other `old` is the value it must hold. `label`, when given, is set on the run as "The op label" says. No updates: Updated, with nothing run and the label not checked. Err(GitError) before git runs: a label ccvcslib does not allow (`label not allowed`); a name not starting with `refs/` (`not a full ref name`); a name holding a NUL or a line break; a name given twice; a delete of a ref that must not exist. When git refuses the transaction and every ref is at its expected value (a held lock, a hook), the answer is an Err with git's message, never Stale. `update_refs(updates)` is this with no label. |

### GitObjects

| Operation | git | Returns |
|---|---|---|
| object_bytes(ids) | q14 `stored_contents` | `Result<Vec<Vec<u8>>, GitError>`, as "`object_bytes` reads stored objects" says. The bytes of each id's stored object, in the order given; a repeated id is answered each time. No ids: an empty Vec, and nothing runs. An id with no stored object is an Err(GitError) and fails the whole call. |
| with_trailers(message, trailers) | q60 `message_with_trailers` | `Result<String, GitError>`: `message` with each `(key, value)` of `trailers` added, by git's trailer rules. It reads no repository and no configuration, as `trailers` (q48) does. gitio returns ccvcslib's text unchanged. With no trailers git still runs, and the answer is the message as git formats it. Err(GitError) before git runs: a message holding a NUL; a key that is empty, starts with `-` or holds `:`, `=`, a line break or a NUL; a value holding a line break or a NUL. |
| tree_of(commit) | q59 `tree_with_paths`, with `commit` as base and from and no paths (the peel) | `Result<Oid, GitError>`, as Step 2's `tree_of` line says. The tree of a commit, an annotated tag or a tree id. A blob's id, or an id that names no object, is an Err(GitError), git's own failure. It reads only the tree, so a commit whose message or person lines are not UTF-8 still answers. A tree id ccvcslib gives that `Oid::parse` refuses is parse's refusal. |
| tree_entry_kind(tree, path) | q46 `tree_entry` (its kind) | `Result<Option<TreeEntryKind>, GitError>`, as "`tree_with_blobs` replaces files' contents in a tree" says. Some(kind) for the entry at `path` from the root of `tree` (a tree or commit id): File (100644), ExecutableFile (100755), Link (120000, not followed), NestedRepository (160000) or Folder (040000). None when the tree holds nothing at `path`. Err(GitError) before git runs: a path that is empty, ends with `/` or holds a NUL. An id that names no object is an Err, git's own failure. |
| tree_entry_typed(tree, path) | q46 `tree_entry` | `Result<Option<Oid>, TreeEntryError>`. Some(blob id) when `path` names a file, an executable file or a link (the link itself, not followed). None when the tree holds nothing at `path`. Err(`TreeEntryError::NotABlob { path, kind }`): the entry is a folder (`kind` is `EntryKind::Tree`) or a nested repository (`EntryKind::Commit`). Err(`TreeEntryError::Git(GitError)`): every other failure. Among them, before git runs: a path that is empty, ends with `/` or holds a NUL. Also an id that names no object, and an entry id `Oid::parse` refuses. `tree_entry` (SPEC-gitio-3) is this with NotABlob made a GitError. |
| write_blob(bytes) | q76 `write_blob` | `Result<Oid, GitError>`, as "`write_blob` and `tree_of_files` write objects" says. The id of a blob holding `bytes` exactly as given. Empty bytes give the empty blob. Writes the object only. |
| tree_of_files(files) | q77 `tree_of_entries`, each pair as q77's `File` kind | `Result<Oid, GitError>`, as "`write_blob` and `tree_of_files` write objects" says. The id of the tree holding exactly those `(path, blob)` files, each a plain file, folders made from the paths' parts. No files: the empty tree. Err(GitError) before git runs: a path q77 refuses (empty, a NUL, a leading or trailing `/`, an empty, `.` or `..` part, given twice, or also another file's folder). A blob the store lacks is an Err with git's message. Writes objects only. |
| tree_with_blobs(base, blobs) | q46 `tree_entry` for each path's kind, then q77 `tree_of_entries`, then q59 `tree_with_paths` | `Result<Oid, GitError>`, as "`tree_with_blobs` replaces files' contents in a tree" says. `base`'s tree (a tree or commit id) with each path's entry pointing at its blob, kept a file or an executable file as `base` holds it. No paths: `base`'s tree. Refused before anything is written (no args, no code), in this order: a path given twice (`<path>: given more than once`), checked over the whole list first; then, path by path, one `base` lacks (`<path>: absent from the base tree`) or holds as a link, a folder or a nested repository (`<path>: the base tree holds a <kind>, not a file`). A refusal by q59 is a GitError with no args, no code and the refusal's text. A blob the store lacks is an Err with git's message. Writes objects only. |

### GitHistory

| Operation | git | Returns |
|---|---|---|
| is_ancestor(a, b) | q43 `is_ancestor` | `Result<bool, GitError>`: true when `a` is reachable from `b`, `a == b` included; false when it is not. A commit git does not know is an Err(GitError), git's own failure, never false. |
| first_parent_list(base, tip) | q41 `first_parent_line` | `Result<Vec<Oid>, GitError>`: the commits on `tip`'s first-parent line that `base` cannot reach, oldest first. Empty when `base` is `tip` or holds it. A `base` that is not an ancestor of `tip` is still an answer, not a refusal. A commit git does not know is an Err(GitError), git's own failure. An id ccvcslib gives that `Oid::parse` refuses is parse's refusal. |
| replay_available() | q56 `can_replay` | `Result<bool, GitError>`, as Step 2's `replay` line says. True when this git has a `replay` command `replay` can use; false when it has none. gitio also answers false when q56 fails with exit status 129 (a git that exits 129 to `replay -h` without printing replay's usage). Any other failure is an Err(GitError). |

### GitFolder

| Operation | git | Returns |
|---|---|---|
| put_on_branch(folder, full_ref, label) | q53 `put_on_branch` in `folder`, with q72's label | `Result<(), GitError>`. Ok: the HEAD of `folder`'s working copy points at the existing full ref `full_ref`; files and index untouched. `label`, when given, is set on the write's environment; Wuji's one caller, folders' attach_head, passes None ("The op label"). Err(GitError), with nothing moved: a folder that is not there (`no folder at <folder>`), refused by gitio before ccvcslib is asked; then, in this order, a label ccvcslib does not allow (`label not allowed`), a name not starting with `refs/` (`not a full ref name`), a name holding a NUL or a line break, and a ref that does not exist (`no such ref: <full_ref>`). |
| path_kind(tree, path) | q46 `tree_entry` | `Result<Option<PathKind>, GitError>`: what `path` names from the root of `tree` (a tree or commit id). Some(File) for a file, an executable file or a link (not followed). Some(Folder) for a folder. Some(Gitlink) for a nested repository. None when the tree holds nothing at `path`. A folder is an answer here, where `tree_entry` refuses it. Err(GitError) before git runs: a path that is empty, ends with `/` or holds a NUL. An id that names no object is an Err, git's own failure. It takes no folder and runs in the `Git`'s repository. |
| index_tree(folder) | q58 `index_as_tree` in `folder` | `Result<Oid, IndexTreeError>`. Ok(tree id): the index of `folder`'s working copy written as one tree. The work is done on a copy, so the real index is not changed. A working copy with no index file yet answers the empty tree. Err(`IndexTreeError::Unmerged { paths }`): the index holds unmerged entries, named from the top of the working copy. Err(`IndexTreeError::Git(GitError)`): every other failure. Among them, before git runs: an empty folder path or one holding a NUL, and a folder that is not there (`no folder at <folder>`). Also a tree id `Oid::parse` refuses. |
| snapshot_tree_excluding(base, excludes) | q57 `files_as_tree` | `Result<Oid, GitError>`, as "`snapshot_tree_excluding` asks q57 `files_as_tree`" says. The tree of every file in the working copy that git does not ignore, starting from `base`, with each `Exclude::Folder(name)` and `Exclude::Path(path)` left out while the files are taken. It takes no folder: it runs in the `Git`'s own `repo`, which must be the working copy's top. The folder's index is untouched. Err(GitError) before anything is written: an exclude q57 refuses (an empty, `.` or `..` part, a leading or trailing `/`, a NUL), and a `repo` that is not the top (`not the top of a working copy`). |
| commit_with_hooks(tree, parents, message, author, committer) | q91 `commit_with_hooks_signed_if_configured`, after q59 `tree_with_paths` with no paths (the peel) | `Result<HookedCommitOutcome, GitError>`, as "Commit hooks" says. Committed { commit, message }: the commit of `tree` and `parents`, with the message as commit-msg left it; no ref moved. Refused(`HookedCommitRefusal { hook, code, output }`): `hook` is `pre-commit` or `commit-msg`; nothing committed. `author` and `committer` are each `Option<&Person>`; a person given with no date is recorded as now, `<unix seconds> +0000`. `tree` may be a commit, an annotated tag or a tree; an id that names none is an Err(GitError) before any hook runs. A signing that fails is the GitError `signing_failed()` reads, as "Signed commits" says. It takes no folder and runs in the `Git`'s repository. |
| is_sparse(folder) | q79 `is_sparse` in `folder` | `Result<bool, GitError>`, as "A whole folder" says. True when the index of `folder`'s working copy holds an entry marked skip-worktree. False otherwise, and false when there is no index file. A folder that is not there is refused before ccvcslib is asked (`no folder at <folder>`). |
| sparse_off(folder) | q85 `sparse_off` in `folder` | `Result<(), GitError>`, as "A whole folder" says. Ok: `folder`'s working copy is whole. The files the sparse patterns left out are written; a local edit, a deleted file and an untracked file are kept; a copy already whole is left as it is; a copy with no index yet is filled whole. A repeat after a stopped run finishes it. A folder that is not there is refused before ccvcslib is asked (`no folder at <folder>`). |
| worktree_fill(folder) | q65 `fill_working_copy` in `folder` | `Result<(), GitError>`. Ok: every file of the revision checked out in `folder` is written, whatever its partial settings, which stay as they are. Local edits to tracked files are written over, not refused. The index is set to that revision, so no tracked file shows as changed. Untracked files are left. A folder that is not there is refused before ccvcslib is asked (`no folder at <folder>`). |

### GitRemote

| Operation | git | Returns |
|---|---|---|
| fetch_ref(remote, src, dst) | q68 `fetch_ref` | `Result<FetchRefOutcome, GitError>`. Fetched: the local full ref `dst` now holds the id the remote has for its full ref `src`, forced, with no other ref written. MissingSource: the remote has no `src`; `dst` is untouched. Err(GitError) before git runs: a remote name that is empty, starts with `-` or holds a NUL (`not a usable remote name`); a `src` or `dst` not starting with `refs/` (`not a full ref name`), or holding a NUL, a line break, `:`, `*` or `^`. A remote git does not know, and a fetch into the branch checked out in a working copy, are git's own refusal, an Err with its exit code. |
| ls_remote(remote, patterns) | q49 `remote_refs` | `Result<Vec<(Oid, String)>, GitError>`: the remote's refs that match `patterns`, each as (id, name as git prints it), in git's order. With no patterns: every ref, `HEAD` included when git lists it. An annotated tag is listed with its own id; git's peeled `^{}` lines are not listed. Err(GitError) before git runs: a remote name that is empty, starts with `-` or holds a NUL; a pattern starting with `-`. A remote git does not know is an Err with code 128. An id `Oid::parse` refuses is parse's refusal. |
| push_labelled(remote, refs, label, atomic) | q69 `push_refs`; with `atomic` true, q69a `push_refs_atomic`; each with q72's label | `Result<Vec<PushOutcome>, GitError>`, as "The op label" and "An atomic push" say. One outcome per ref, in the order of `refs`: Pushed; UpToDate (the remote's ref already held the id); or Refused(`PushRefusal`): StaleLease, NonFastForward, Hook (a hook on the remote declined) or Other(git's summary, verbatim). A ref git refused is an outcome, not an error. Each `PushRef { refname, new, lease }`: `new` None deletes; `lease` is Unleased (git's fast-forward rule alone), Absent (the ref must not exist) or At(id). No refs: an empty Vec, with nothing run or checked, the label included. With `atomic` true and one ref refused, the remote keeps every ref: each ref git did not refuse for its own reason is Refused(Other(`atomic push failed`)), and one already holding the pushed id is UpToDate. Err(GitError) before git runs: a label ccvcslib does not allow (`label not allowed`); a remote name that is empty, starts with `-` or holds a NUL; a ref name not starting with `refs/`, or holding a NUL, a line break, `:`, `*` or `^`, or given twice; a delete whose lease is not At (`a delete needs At: <ref>`). A push git refused before sending anything (a local pre-push hook) is an Err with git's message; GitError's
is_pre_push_refusal reads it, and is_unreachable reads a remote git could not reach ("Reading a remote's failure"). So is an atomic push to a remote that does not take one; no ref is then pushed one by one. |
| remote_push_urls(remote) | q49 `remote_push_urls` | `Result<Vec<String>, GitError>`: the URLs git would push the configured remote `remote` to, as git resolves them. gitio returns ccvcslib's list unchanged. A remote with no url answers its own name, so a configured remote never answers an empty list. A remote that is not configured is an Err(GitError) with code Some(2). Err before git runs: a name that is empty, starts with `-` or holds a NUL. |

### GitObjects: disk_usage_only (wave 3, Orc #19307)

In wave 3 disk_usage_only becomes a GitObjects method, `disk_usage_only(&self, refs: &[String]) -> Result<u64,
GitError>`, since it reports stored-object bytes. gitio's generic inherent form goes in the same change, and folders'
disk calls it through `&G`. git-memory's answer is in SPEC-api.

| Operation | git | Returns |
|---|---|---|
| disk_usage_only(refs) | q50 `bytes_only_reached_by` | `Result<u64, GitError>`: the bytes on disk of the stored objects only `refs` reach and no other ref does. It is an upper bound. No refs: Ok(0), with no git run. Err(GitError) before git runs: a ref not starting with `refs/` (`not a full ref name`); a ref holding `..`, `@{`, a NUL, whitespace or any of `^ ~ : ? * [ \` (`not a plain ref name: '<ref>'`). A ref git does not know is an Err with git's exit code, its words naming the ref. Its trait form takes `refs: &[String]`, since a generic method cannot sit in an object-safe trait; today's generic `disk_usage_only<S: AsRef<str>>` has one caller, which passes a `Vec<String>`. |

## Commit hooks (on ccvcslib q74, ADR 0006)
- `Git::commit_with_hooks(tree, parents, message, author, committer) -> Result<HookedCommitOutcome, GitError>`;
  `HookedCommitOutcome::{Committed{commit, message} | Refused(HookedCommitRefusal{hook, code, output})}` (the names
  as built, ADR 0007). author and committer as commit_tree takes them. gitio's step-1 `commit_hooks`, its
  `HookRefusal` and the runner pieces they use are gone.
  - `Committed`: the commit of `tree` and `parents` with the message as commit-msg left it, and that message, so
    the caller can read its trailers. No ref moved.
  - `Refused`: `hook` is pre-commit or commit-msg; `code` is the hook's exit code (`i32`; 128 plus the signal for a
    hook killed by one); `output` is its stdout then its stderr as one text, as git gives them back. Nothing
    committed.
- How the hooks run is q74's (ccvcslib section 9): git finds and runs them (`core.hooksPath`, relative or not, else
  the common store's `hooks/`; a missing or non-executable hook skipped), at the work-tree top (bare: the git dir),
  on a private index holding `tree` (a sparse folder's out-of-cone paths skip-worktree, so a hook's `git status`
  shows nothing deleted), with `GIT_EDITOR=:` and the user's locale. pre-commit first; its refusal skips
  commit-msg. The folder's own index and files are never written. No time limit, and the hooks take no slot. The
  commit holds `tree` whatever a hook adds to the index. No skip flag.
- A caller that does not use the commit leaves it unreachable, and git's gc reaps it: squash's Same and
  Unreadable, and a save whose commit-msg dropped or changed a Wuji trailer (it commits again with commit_tree).
- Callers: ccwuji save (and the save ccwuji join makes of unsaved work first; refused: no commit, no branch move, no
  save op, the index as it was; the safety snapshot taken before it stands, nothing joined), ccwuji commit-files (zone
  and integration folders) and land squash make their commit with it. On `Refused` (save: no commit, no branch move,
  no save op, the index as it was; the safety snapshot taken before it stands; the others move nothing): cli exit 3,
  the hook's output shown. ccwuji snapshot, replays, resolved commits, partner merges, landing merges and
  remake_orphans run no hooks (snapshot is the end-of-turn safety copy; the rest carry no new content, as git rebase
  and merge).
- Tests: ccvcslib's prove how the hooks run. The callers' tests stay: a refusing pre-commit and a refusing
  commit-msg, each with nothing committed; a commit-msg edit kept.

## Who commits (ADR 0108)
- **The pass-through.** ccvcslib clears inherited git variables (its section 6). From the pin that passes them,
  `GIT_AUTHOR_NAME`, `GIT_AUTHOR_EMAIL`, `GIT_COMMITTER_NAME` and `GIT_COMMITTER_EMAIL` are the exceptions: each
  reaches git as Wuji's caller set it. No other variable does, the dates included.
  - Creator asked Ccvcslib for it (#15528). The pin line names its tag when it ships, and until then the four do
    not reach git.
  - ZIT: with the four set and no `user.name` or `user.email`, `commit_tree` writes a commit with that author and
    committer. With `GIT_AUTHOR_DATE` set, the date is not the one given.
- **`config_setting(key) -> Result<Option<ConfigSetting>, GitError>`.** It asks q92 `config_origin` in the
  repository, as hooks_path_setting does, and answers the same shape. `ConfigSetting {value, scope, origin}` is
  HooksPathSetting's shape.
  - hooks_path_setting is `config_setting("core.hooksPath")`, through one private function, so nothing is
    duplicated.
  - Used by cli's identity check (`user.name`, `user.email`).
- **`GitError::is_identity_unknown`.** True when git's stderr holds `Author identity unknown`, `Committer identity
  unknown`, `unable to auto-detect email address` or `empty ident name`: git's words, read in the C locale ccvcslib
  sets.
  - ZUT: each of the four, and an unrelated failure.

## Reading a remote's failure (ADR 0128, WO-gitio-push-unreachable)
When git cannot reach a remote, or a local hook stops a push, git writes no per-ref lines, so push_labelled and
ls_remote answer Err(GitError) as before. Two pure readings of that error, on GitError beside is_identity_unknown,
tell the cases apart. They read git's words in the C locale ccvcslib sets. No answer type changes, so backup,
publish and promote answer as they do now.
- **`GitError::is_unreachable`.** True when the exit code is 128 and stderr holds `Could not read from remote
  repository` or `unable to access '`. That covers a remote name git does not know, a path that is not a
  repository, a host that does not resolve and a connection refused, over a path, ssh or https. An ssh key that is
  refused also ends in `Could not read from remote repository`, so it reads as unreachable too.
- **`GitError::is_pre_push_refusal`.** True when the exit code is 1 and stderr's last line starts with `error: failed
  to push some refs to `. git writes that line when a local pre-push hook exits non-zero. A remote's refusal of a ref
  never reaches here: git reports it per ref, and gitio answers it as Refused(Hook) or another outcome.
- Checked against git 2.54.0 on 2026-12-23 in throwaway repositories: an unknown remote name, a missing path and an
  ssh host that does not resolve each exit 128 with `fatal: Could not read from remote repository.`. An https
  host that does not resolve, and an https connection refused, each exit 128 with `fatal: unable to access '<url>':
  ...`. A refusing pre-push hook exits 1 with its own output, then `error: failed to push some refs to '<url>'`, and
  no porcelain line.
- ZUT: each wording above; an exit code that does not match; an unrelated failure.
- ZIT (gitio): push_labelled to a missing path is_unreachable; push_labelled with a refusing pre-push hook
  is_pre_push_refusal; ls_remote of an unknown remote name is_unreachable.

## Signed commits (ADR 0093)
- **Wuji signs a commit whenever git would.** Every commit gitio writes, through commit_tree (q54) and
  commit_with_hooks (q74), is signed exactly when `git commit` in that repository would sign it. That is when
  `commit.gpgSign` is true in the config git reads there, whatever its scope. It is signed with what that config
  names: `user.signingKey`, `gpg.format` (`openpgp`, `ssh` or `x509`) and the program for that format
  (`gpg.program`, `gpg.ssh.program`, `gpg.x509.program`). With `commit.gpgSign` unset or false, nothing is signed,
  as now. That covers every commit: saves, snapshots, replays, resolved commits, absorb's, partner and landing
  merges, squashes, commit-files and the hotfix's. gitio reads none of these keys: ccvcslib reads the one it
  needs, and git applies the rest.
- **How: ccvcslib's signing forms.** v0.7.3 gives them as `commit_tree_signed_if_configured` (q54's) and
  `commit_with_hooks_signed_if_configured` (q74's). gitio's commit_tree and commit_with_hooks ask these in place of
  the plain forms, which never sign. A signer that holds git's output open past ccvcslib's 60 s limit is stopped,
  and the answer is Unavailable ("git could not be run"). Before them, q54 runs `commit-tree --no-gpg-sign` and q74 runs `git -c
  commit.gpgsign=false commit`, so nothing is signed whatever the config says. The two git commands differ:
  - `git commit` applies `commit.gpgSign` itself, so q74's signing form leaves out `-c commit.gpgsign=false`.
  - `git commit-tree` ignores `commit.gpgSign` (git 2.56.0 writes an unsigned commit with it true, and calls no
    signer). So q54's signing form reads `commit.gpgSign` as git reads it for that repository, as a boolean, and
    passes `-S` exactly when it is true, else `--no-gpg-sign` as now. A bare `-S` signs with `user.signingKey`,
    or the committer's identity when it is unset, and with `gpg.format` and its program, as `git commit` does
    (checked on git 2.56.0 with an ssh key: `git verify-commit` accepts it). A value git cannot read as a boolean
    is an error, and nothing is committed. The signer runs with stdin null and no terminal, reaching the user's
  agent (gpg-agent, ssh-agent) through the environment it inherits. A key that needs a passphrase no agent holds
  fails rather than waits, and a signer that never returns is stopped at the call's time limit.
- **A signing that fails** is a typed answer, `SigningFailed { output }`, the signer's stderr as git gives it.
  Nothing is committed, and the caller moves nothing. cli answers it as SPEC-cli 01 "A commit that could not be
  signed" says.
  - Where it sits (ADR 0093, as gitio planned it): commit_tree and commit_with_hooks keep their return types, and
    `GitError` gains no field, as for a git killed by a signal (ADR 0081). ccvcslib's signing failure is an answer,
    not a failed git, so it becomes a `GitError` with no args and no code (as built), and stderr `could not sign the
    commit`, then `: <output>` when the output is not empty.
  - gitio exports `SigningFailed { output: String }`. `GitError::signing_failed(&self) -> Option<SigningFailed>`
    is Some exactly when stderr is that bare text or starts with `could not sign the commit: `, with `output` the
    rest. It reads only stderr and runs no git. cli asks it, as it asks `is_unavailable()`, and never reads the
    text itself.
- **What git checks, not Wuji.** Wuji never verifies a signature, and never reads `user.signingKey` to decide
  anything. A commit Wuji did not write (an agent's own, a remote's) keeps its signature or lack of one.
- **Tests.** ccvcslib's prove the forms sign with an ssh key in a throwaway repository and its config. gitio's ZITs:
  with `commit.gpgSign` true and an ssh signing key made for the test, commit_tree and commit_with_hooks each give
  a commit `git verify-commit` accepts; unset, the commit has no signature; with a missing key, SigningFailed and
  no commit. The tests never touch the user's own keys or agent.

## Tests
- ZUT (coders, test-writer): argument building and every parser, on captured git output bytes. No git process in a ZUT.
- ZIT (gitio's test-writer, real git on throwaway repos): each operation against a throwaway repo made by a test helper (`TestRepo`: tempdir,
  `git init`, removed on drop). Include: merge_tree conflict lists; `merge=union` honoured only with --attr-source;
  update_refs refusing on a stale expected value with nothing moved. snapshot's ZITs prove that a snapshot
  leaves the folder's index byte-equal.
