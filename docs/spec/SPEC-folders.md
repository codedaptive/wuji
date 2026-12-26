# SPEC folders

Every folder is an ordinary git worktree. From wave 3 it depends on wuji-types and wuji-api only (below).

## Wave 3: folders over the traits (ADR 0122)
- **What folders is.** The logic: every decision and record text in this spec. It reaches git through the git
  traits, the op log through LogOps, and the disk through FileSystem (SPEC-api). It holds no `std::fs`, clock,
  `libc` or `windows-sys` call, and depends on no gitio or oplog.
- **Git.** Each function that takes `git` takes `&G`, `G: ?Sized` bound by the traits it calls: GitRepo, GitRefs,
  GitObjects, GitHistory and GitFolder (no GitRemote).
  - FolderSetup is `FolderSetup<'a, G: ?Sized>` with `git: &'a G` and `fs: &'a dyn FileSystem`, its other fields
    (path, floor_bytes, sweep, actor) as before. The make forms
    (make_zone_folder_waiting, make_request_folder_waiting, make_request_folder_on_waiting) take
    `&FolderSetup<'_, G>` with `G: GitRepo + GitRefs + GitFolder`. set_zone_merge and rewrite_request_base take
    `git: &G` with `G: GitRepo`. folder_presence takes no `git` (`folder_presence(fs, worktree)`), as WO-folders-8
    gives it. This is as built at zone/folders d251a75a5.
- **The op log.** Each function that applied ops, took a lock or recovered through oplog takes `log: &L`, `L:
  LogOps` (`+ ?Sized` where it takes no lock). The `pids` argument goes: the log's store gives the probe (ADR 0109's
  pids and folders_wait become the log and the LockWait). Each such function's signature in this spec takes
  `git`, `log`, `fs` first, with no `pids`, and a `wait` where it waits ("The wait", "Its shape"). The `log` is an argument, never
  a FolderSetup field: the make forms take `setup` (which holds `git` and `fs`), then `log`, with no `fs` argument
  of their own, as built at zone/folders d8a82c2ee.
- **The clock.** folders reads no clock. `disk` and `sweep_build` take `now: u64`, in unix seconds, from their
  caller in place of oplog's unix_now. cli reads the clock and passes it.
- **The disk.** Each function that read or wrote a file takes `fs: &dyn FileSystem`, except the make forms, which
  read it from `setup`. Into wuji-system go, as
  FileSystem methods: the build-output clone (clone_build_dirs, copy_tree, dir_fd, dir_path, is_link), measure_tree,
  the free-space reads (statvfs_free_bytes, free_bytes_available_to_caller) and volume_of. folders keeps the
  decisions and the record text, and calls FileSystem for each read, write, rename, list and removal: the folder
  record and its lock file, the set-aside records and the set-aside moves, the need log, the sweeps' removals, the
  presence walk (walk_up, read_root_answer) and existing_folder.
- **Argument order.** `git`, then `log`, then `fs`, then the arguments as before. A function that took `common`
  only to reach the op log or a file drops it, and reads the common dir from `git` where it needs a path.
- **No path forms.** cli and land change their calls in the wave's set (SPEC-layers "A crate not yet converted").
- **Tests.** folders' own tests, zut and zit, reach git only through git-memory, the op log only through
  LogMemory and the disk only through system-memory. What the stand-ins cannot hold goes to its owner:
  - what real git does with a worktree, a sparse cone, a locked worktree's admin files, or the receipts and
    identical-untracked takes: gitio's contract or own tests;
  - a real clone, measure, free-space or volume read: wuji-system's own tests;
  - a folder verb end to end: the program's end-to-end tests.
  - One exception stands for now: `tests/held` keeps a few cases on real git, the real op log and the real disk,
    reaching gitio, oplog, testkit and wuji-system, which folders names as dev-dependencies only. They wait for
    git-memory's test hooks and cli's uninit leftover checks, which let each case move to the stand-ins or to its
    owner, or go. The exception ends when WO-folders-standin-held joins.

## Wave 5: folders for verbs (ADR 0142)
- **`Folders` implements FoldersOps** (SPEC-api "Wave 5", its FoldersOps table): one method for each of the 33
  folders functions with a git or a file in them that cli's code calls today, each one call of the function. It
  is made over the git, the log and the FileSystem. The make forms' FolderSetup is built inside the method from
  those and the method's own arguments (`path, floor_bytes, sweep, actor` first), so the trait carries no
  FolderSetup, and FolderSetup stays in folders.
- **What moves to wuji-types** (SPEC-api, wuji-types "wave 5"): the pure attempt_branch, attempt_path,
  attempts_of, check_need_paths, gaps, request_branch, requests_made, snap_ref, sparse_paths and zone_branch, the
  constants DEFAULT_BUILD_DIR, DEFAULT_FLOOR_BYTES and TRYSNAP_REF_PREFIX, and the types verbs names. folders
  imports them from wuji-types.
- **What a verb passes in.** The clock reading `now` that disk and sweep_build take comes from verbs, which reads
  it from LogOps' unix_now. The wait (LockWait) comes from verbs too. folders still reads no clock.
- **folders-memory** is FoldersMemory (SPEC-api), in the folders zone. The pure decisions it answers itself (a bad
  name or path judged from the arguments alone) move to wuji-types where they are not there yet, so folders and
  FoldersMemory call one copy.
- **The record's text, public** (ADR 0186; Orc #29486, folders ozyxykkk#1). `folders::record` exports what
  writes and reads a record's JSON, so it is encoded in one place (house rule 1):
  `encode_folder_record(&FolderRecord) -> String`; `CheckoutRead { record: CheckoutRecord, volume: Option<u64> }`
  and `encode_checkout_record(&CheckoutRead) -> String`; `decode_folder_record(text) -> Result<FolderRecord,
  RecordError>`; and `record_path(git_dir) -> PathBuf`, where the record lives. folders' runner of SPEC-api's
  contract::folder_records writes its seed records through the encoders, never JSON of its own. They change no
  record's bytes, and nothing outside folders writes a record.
- **Unchanged.** Every folders function, its arguments, its answers and folders' own tests, except that
  force_remove_set_aside loses its unused `_saved` argument. Wave 5 adds the impl and the stand-in; it changes no
  behaviour.

## WO-folders-1: make a folder
- `make_zone_folder(zone, paths, start: Option<&Oid>)`: a missing `zone/<zone>` is created at `start` through oplog
  apply (old = absent), never by `worktree add -b`, so it is logged and undoable. Worktree on that branch,
  `--no-checkout`, then sparse_set
  (cone) to the zone's paths, its in-repo dependencies and the root build files, given by the caller; then checkout.
- **What goes to git's cone** (ADR 0033): cone mode takes folders only. Each time a cone is set
  or added to (make and its refill, a zone folder's paths set again, need, remake_orphans), each path is handed to
  git this way. A path is a file when the folder's index or the reference tree holds it as a file: either is
  enough, since a folder move sets the index before HEAD follows (cli's move_zone_folder). The reference tree is
  the tree of the commit the folder is on or moving to (ADR 0137):
  - HEAD's tree, by default;
  - the target's tree when the cone is set for a commit the folder moves to. set_zone_paths_waiting takes an optional
    target: cli's plain refresh passes the zone tip it then moves the folder to, its refresh onto a partner merge
    passes the merge, and a zone restart passes its start;
  - for remake_orphans, the remade commit's tree, which it judges by alone, in place of the index too.

  Elsewhere the index is always judged first. A top-level file is left out,
  since cone mode always checks those out. A nested file is replaced by its parent folder. Any other path (a folder,
  a gitlink, a path neither holds) goes as it is. The list keeps
  each folder once, in the order first met. Only what git is given changes: the record's work-order and needed
  paths, and needs.jsonl, keep each path as it was asked. So a needed file's siblings are checked out with it, yet
  save still counts them outside the request's paths (SPEC-cli 02).
- **`.` is the whole tree** (ADR 0054). A folder's paths may hold `.`, alone or with others: a zone's config paths
  (`ccwuji init --zone orc=.`), `ccwuji folder request --paths .`, and the paths set_zone_paths and narrow are given.
  sparse_paths takes a lone `.` or `./` as one entry, kept as `.` in the record; a `.` part in a longer path
  (`./a`, `a/./b`, `a/.`) is still refused. Make and need pass every path through it, so a record holds no other
  `.` part (save's check relies on this, SPEC-snapshot WO-snapshot-3). A cone holding `.` is the whole tree, so its folder is whole: git keeps no sparse
  checkout for it, and every path of the tree is in it. Git's cone mode stores a lone `.` as no path at all, which
  covers the top-level files only (git 2.54.0; SPEC-api git-memory, "Sparse paths"). So `.` is never handed to git.
  - Made whole: worktree_add, then gitio sparse_off, which fills a folder that has no index yet. A repeat runs
    sparse_off again, which finishes an interrupted fill and leaves a filled folder's files as they are. Any folder
    may be whole: a zone folder, a request folder, and the attempt folders made from a whole request.
  - Turned whole in place: a sparse folder whose cone gains `.` is turned whole with sparse_off, which keeps every
    local edit. That is set_zone_paths given `.`, or a zone folder set onto a merge with a partner whose paths hold
    `.` (SPEC-cli 05 `folder refresh --with`). A whole folder whose cone loses `.` is made sparse by sparse_set, as
    any cone is set.
  - Whole or not is asked of git (gitio is_sparse), never read from the record: narrow writes no record, so a whole
    folder narrowed to paths without `.` still has `.` in its record (ADR 0102).
  - **A zone folder's record holds the paths set_zone_paths was last given** (as built, ADR 0102): on a partner
    merge that is the zone's paths with each partner's (SPEC-cli 05 `folder refresh --with`), so a partner's `.` is
    in the record while the folder stands on the merge, and the refresh back writes the zone's own again.
  - **A refill** (make's repeat; ADR 0102) of a folder whose record's cone holds `.`: is_sparse answers false (a whole folder,
    or one whose fill was interrupted before git kept a sparse checkout): sparse_off, which finishes the fill or
    leaves the files as they are. is_sparse answers true: the folder was narrowed since it was made (narrow writes no
    record), so the refill leaves its cone as narrow set it and runs neither sparse_set nor sparse_off. A record
    without `.` refills with sparse_set and checkout, as before.
  - **remake_orphans** reads whole or not from the record (ADR 0102). An attempt folder's record always says what git would:
    widen and narrow refuse an attempt folder (WO-folders-9), and only a zone folder is turned whole in place.
  - In a whole folder, need, widen and remake_orphans run no sparse_add, which git refuses in a folder that is not
    sparse. Widen answers already in the cone, and need records the path as WO-folders-2 says. Widen of a path the
    repository does not hold is still refused there, as FolderError::Plan naming the path, with nothing changed. Need and widen refuse
    `.` itself, naming it, since each adds a path inside the tree. Narrow of a whole folder to a cone holding `.`
    runs nothing and answers `changed` false. A whole folder's ConeSet `paths` is `["."]`.
- **A zone may have no paths** (ADR 0054). A zone folder's list may be empty: a zone whose config paths are `[]`, in
  a repository with no root files. make_zone_folder, set_zone_paths and narrow then set git's empty cone, which holds
  the top-level files only, as fill_folder already sets an empty git cone. A request or attempt folder still needs at
  least one path. A request in such a zone is made with its own paths, as every request is.
- **Tests** (ADR 0054). ZUT: sparse_paths takes `.` and `./` and refuses `a/./b`; it takes an empty list for a zone
  folder and refuses one for a request. ZIT (folders zone): a zone folder and a request folder made with `.` hold
  every file of their commit and are not sparse (gitio is_sparse); widen there answers `changed` false, and need
  writes its line; narrow there answers `changed` false; set_zone_paths given `.` turns a sparse zone folder whole
  and keeps a local edit; a zone folder made with an empty list holds the top-level files only.
- `make_request_folder(zone, request, paths)`: branch `req/<zone>/<request>` at the zone's newest commit, created
  through oplog apply (old = absent); sparse to `paths`. The store steps run one at a time per store (lock
  `folders`). The fill runs after them, under the folder's own lock ("Two locks", below).
- **The folders wait** (ADR 0057; SPEC-oplog WO-oplog-3). Each entry point that takes `folders` or a folder's lock
  is a `_waiting` form that takes the caller's wait and takes the lock through the log's waiting lock (LogOps,
  "Wave 3" above). There is no plain form: the default, 120 seconds, is the cli's (`WUJI_FOLDERS_WAIT_SECS`,
  SPEC-oplog WO-oplog-3).
  Once no caller uses a plain form, it goes as dead code. Tests that meet a held lock pass a wait of 0.
- **Two locks: the store's and the folder's** (ADR 0109).
  - **`folders`**, one per store, covers only what every folder of the store shares:
    - the branch op of every verb but a folder move and a zone restart (their branch ops run under the folder's
      lock and `oplog`, below);
    - the worktree entry: `worktree add --no-checkout`, git's lock on the entry, and attaching its HEAD to the
      branch (attach_head);
    - the folder's record;
    - needs.jsonl's lines.

    It is released before any checkout. So no run waits behind another folder's fill.
  - **`folder-<id>`**, one per folder, covers the folder's checkout: make's fill (sparse_set and checkout, or
    sparse_off), a refill (make's repeat, remake_orphans), need's sparse_add, set_zone_paths's cone set, widen,
    narrow, a folder move (move_folder_with_receipts), and a zone restart's checkout (restart_zone_waiting).
    - `<id>` is the name of the folder's admin folder under `<git-common-dir>/worktrees/`, when that name meets
      SPEC-oplog's folder-id rule ("What a name may hold"), which folders asks of `oplog::folder_id_is_valid`.
      - git names the admin folder after the folder's last path part and adds a number when that name is taken. So
        a long or non-ASCII request name can give a name outside the rule. Such a folder's id is `x-` and 32
        lowercase hex digits: FNV-1a 128 over the admin name's UTF-8 bytes, offset basis
        `0x6c62272e07bb014262b821756295c58d`, prime `0x0000000001000000000000000000013b`.
      - The digest is pure, needs no crate, and never changes, so every ccwuji build names one folder's lock alike.
        Every folder can take its lock, whatever its request's name.
      - An admin name that is not UTF-8 is NotAFolder: Wuji names every folder from text, so such a worktree is
        not one of Wuji's.
      - ZUT: an admin name that meets the rule is its own id; a 101-byte one and a non-ASCII one are each `x-` and
        their digest; the digest of a fixed name matches a fixed answer.
    - Two runs on one folder never write its sparse list or its files at once.
    - Runs on different folders never wait for each other's checkout.
  - **The order.**
    - `folders` and a folder's lock come after every other lock a run holds (`land`, `join-<zone>`), and before
      `oplog` (SPEC-oplog WO-oplog-3), as uninit takes them. A run that takes both takes `folders` first.
    - make, need and set_zone_paths take `folders` for their store steps inside folders, and release it before
      they take the folder's lock.
    - remake_orphans takes them the other way round, one at a time and never both: each folder's lock for its
      index, released, then `folders` for that folder's branch op (WO-folders-6), so a kill leaves an orphan the
      repeat finds.
    - A run that sets a folder aside or removes it (remove, `--drop`, keep, drop, sweep, uninit) takes that folder's
      lock while it holds `folders`, before it touches the folder. So no folder is set aside in the middle of its
      checkout. A run that sets several folders aside takes every one of their locks, in the order it lists the
      folders (below), before its op's step; a held one (or a BadName) refuses before any folder is set aside, so
      taking the locks is all or nothing (Coord-cli #16929). What runs under them is each run's own, as its section
      says: uninit's remove_every_folder runs one op per folder, and a folder git will not remove stops it with the
      folders before it staying removed (WO-folders-5, SPEC-cli 09).
      - cli takes `folders` for these verbs, inside `join-<zone>` where the verb holds it, with the folders wait,
        as sweep does.
      - folders' set-aside and teardown functions take the folder's lock under it, with the caller's wait.
    - A folder move (move_folder_with_receipts) takes only the folder's lock, inside folders, under the lock its
      caller holds (`join-<zone>` or `land`). It writes no record, so it needs no `folders`; its op (when the branch is at `old`) takes `oplog` last,
      as every op does (ADR 0111). When the run already
      holds that folder's lock (a set-aside run that also moves the folder), the move runs under it and does not
      take it again.
    - A zone restart (restart_zone_waiting, SPEC-cli 05) runs inside `join-<zone>`. Its record step runs under
      `folders`, which it releases before the checkout. It then takes the zone folder's lock, and its
      `folder-restart` op takes `oplog` last, as a folder move's does; the op's step (the files, the index and the
      cone) runs under both. The folder's lock is never taken inside the op's step, since `oplog`'s holder waits
      for no other lock.
    - set_zone_paths reads the folder's unsaved state under `folders`, before it writes the record, so a refusal
      writes nothing. The read writes nothing itself.
    - **A run that holds more than one folder's lock at once** (keep, drop's attempts, sweep, uninit) holds
      `folders` from before it takes the first until it releases the last. It takes them in the order it lists the
      folders. So only one such run holds folder locks at a time, and no two of them can wait for each other.
      A run that releases each folder's lock before it takes the next (remake_orphans) needs no order.
    - A run holding a folder's lock waits for no lock but another folder's, and `oplog`, which every op takes
      last and whose holder waits for no other lock. Only a run that holds `folders`
      throughout, as above, does that. So no two runs wait for each other. No run takes a folder's lock it already
      holds.
  - **The checkout reads the record under the folder's lock**, and sets the cone the record gives as it stands
    then. So a need that wrote the record in between is in the cone, and narrow's cone is the record's.
    - A folder with no record before the first step (widen or narrow on a folder already removed) is
      NotAFolder, as any path with no Wuji record is; RemovedMeanwhile is only for a record gone between the steps.
    - When the record is gone (the folder was removed between the two steps), the checkout touches nothing and
      answers `FolderError::RemovedMeanwhile {folder}`. cli reports it as exit 3, naming the folder, nothing
      changed.
  - **The wait.** A folder's lock is waited for as `folders` is: the caller's bound (the folders wait, above) and
    the fair queue (SPEC-oplog WO-oplog-3). Held past the bound, the answer is exit 4, naming the holder and since
    when. Each folders function that waits for `folders` or a folder's lock takes the caller's notifier and hands
    it to oplog's with_lock_notifying, so the caller can name the lock and its holder when the wait starts (SPEC-cli
    01).
    - **Its shape.** The bound and the notifier travel as one value, `folders::LockWait<'a> {bound: Duration,
      notify: &'a dyn Fn(&LockName, &LockRecord)}`, Copy, with public fields. Every public waiting function takes it
      as its `wait` argument, so no signature grows for the notifier, as ADR 0119 did for oplog.
    - notify is a Fn, not a FnOnce, because one call may wait on several locks (a restart's `folders` and then the
      folder's lock; with_folder_locks). It is called once for each lock whose wait starts, with that lock's name.
    - FolderLocks carries the LockWait along the set-aside chain. FolderSetup and RestartZone, which are setup
      values, do not hold it.
  - **A kill between the two steps** leaves the branch, the worktree entry, the record and the lines standing, and
    the checkout not run or half run. The repeat finishes it:
    - make's repeat refills, as "Repeat-safe" below says;
    - need's repeat adds nothing to the record and runs sparse_add over every needed path;
    - set_zone_paths's repeat with the same paths writes no record, and its second step still sets the cone from
      the record, since that step runs even when the record already held those paths;
    - widen and narrow are repeated as they are.
  - **Tests** (ZIT, folders zone):
    - With folder A's lock held by the test, a make of A writes its record and branch, then waits. A make of
      folder B finishes meanwhile. Releasing A's lock lets A's fill finish.
    - With A's lock held, `folders` is free: a need on B finishes.
    - A remove of A waits for A's lock, holding `folders`, and then removes it.
    - A checkout whose record was removed between the steps answers RemovedMeanwhile and writes nothing.
    - With A's lock held, a set_zone_paths of A writes its record and then waits; a move of A waits, and
      `folders` stays free meanwhile.
- Every folder gets its record: kind, zone, request, base commit, work-order paths, needed paths, parent, the
  volume it was made on (WO-folders-8), and for a request on its partners' merge an optional last key `partners`
  (WO-folders-7). Every folder is also locked in git as it is made, so git never prunes it on absence alone
  (WO-folders-8).
- Repeat-safe: an existing folder with the same record gets sparse_set and checkout run again (finishing an
  interrupted fill; a record holding `.` refills as "A refill" above says) and is returned, with no second folder and no refusal; a different one is a refusal naming it.
  One exception: a same-record folder whose index has unmerged entries (seen through gitio status_paths) was
  already filled, so the repeat skips the refill and returns the record, touching nothing.
- A link at the folder's path is NotAFolder `{path, reason: "a link is at this path"}`, for a zone folder's make
  and a request folder's alike. That holds for every link: to a folder, empty or not, to a file, or dangling.
  The link is never followed, and nothing at its target is read. It is checked with the other make checks under
  the lock, before the zone branch, the worktree, the record or any op is made, so a refused make leaves nothing
  (Orc #19145).
- Refuses when free disk is under the floor (default 10 GB, caller may set), naming what a sweep would free.
  Free disk is the space on the folder's volume that the caller may use, space the system frees on demand
  included. It is always asked of the system itself: no program is run (never `df` or `du`) and no output is read
  (ADR 0035).
  - On macOS it is the volume's available capacity for important usage (Foundation's
    `volumeAvailableCapacityForImportantUsage`, the resource key `NSURLVolumeAvailableCapacityForImportantUsageKey`
    asked of the folder's URL). It counts what macOS frees when asked (purgeable files, local snapshots), which the
    free blocks alone leave out.
  - On Linux, and every other Unix but macOS (the BSDs among them), it is `statvfs`'s blocks available to the
    caller times its fragment size (`f_bavail * f_frsize`), asked through `libc`.
  - On Windows it is GetDiskFreeSpaceExW's bytes free to the caller, asked through the `windows-sys` crate (Windows
    only) (SPEC-platforms, ADR 0025).
  - A call that is `unsafe` sits in one file per platform whose header says why, as dir_fd.rs's calls do. These
    reads live in wuji-system, behind FileSystem's free_bytes (SPEC-api System), and the crates they need are
    wuji-system's alone. A volume the system cannot answer for is DiskProbe, naming the path asked and the system's
    error; never a guess.
  - DiskProbe's words are one set on every platform. `path` is the path asked, and `reason` is free_bytes' error
    text as the system gave it, with no call named and the path not repeated: the call differs by platform, and
    the path is already in `path`.
  - **Why 10 GB** (ADR 0097). The floor is checked only when a folder is made. What fills the disk comes after:
    each agent's build in its folder. Build output measured about 4 GB per agent folder (tessera's 30 trees once
    held 125 GB). Only macOS shares a parent's build output copy-on-write: on Linux a folder builds from nothing, and
    on Windows the parent's is copied at its full size (WO-folders-3). So the floor leaves room for about two such
    builds after the folder that passed it, and a smaller one lets the second agent's build fill the disk halfway
    through a run. A repository with small builds sets its own floor (cli's `--floor-bytes`, SPEC-cli 01).

## WO-folders-2: need and the gap
- `need_waiting(git, log, fs, folder, paths, actor, wait) -> Result<Needed, FolderError>` (ADR 0099; the log gives
  the lock's process probe, as "Wave 3" above says): sparse_add of the paths as WO-folders-1's cone rule gives them
  (a nested file adds its parent folder), and each path itself added to the record's `needed` list; `actor` is who
  asked, written to the lines below, and `wait` how long a held `folders` or folder lock is waited for and whom to
  tell when the wait starts ("The wait"). `gaps()` = needed minus
  work-order paths. Repeat-safe.
  - `paths` is one or more; an empty list is a Plan refusal with nothing written. Every path is cleaned first
    (need_path), and any it refuses, `.` included, is that refusal, naming the path, with nothing written. A path
    given twice counts once. folders does not check that a path is at the folder's commit: cli does, before any
    lock.
  - `check_need_paths(paths) -> NeedPathsChecked { clean, refused }`: the same cleaning, pure, with nothing
    written, so cli can name every refused path at once before any lock. `clean` holds the cleaned paths, each
    once, in the order first given. `refused` holds each refused path as given, once, with need_path's reason
    (PlanError), in the order given. An empty list gives both empty.
  - Then, under `folders`, the record is read once, and written once with every path not already needed added,
    only when there is one. Each path gets its needs.jsonl line, as "Every widening is recorded" below says, the
    repeat's mending included. `folders` is then released.
  - Under the folder's lock (WO-folders-1, "Two locks", ADR 0109), the record is read again, and one sparse_add
    sets the cone every needed path gives. git writes the sparse-checkout file once, and a repeat that adds nothing
    still finishes a kill between the record write and sparse_add.
    - It is skipped when the folder is whole or that cone is empty.
    - The order stays record, lines, sparse_add.
  - `Needed { record, added }`: the record as it now is, and `added` the cleaned paths this call put in the
    `needed` list, in the order given. A path given and not in `added` was already needed.
  - The one-path form goes: cli is its only caller and passes a list.
- **Every widening is recorded** (ADR 0031; Bob: "record every 'need' widening and report the
  count"). A `need` that adds a path not already in the record's `needed` list appends one line to
  `<git-common-dir>/wuji/needs.jsonl` under the `folders` lock: `{"time", "zone", "request", "path", "gap":
  true|false, "actor"}`, `time` in unix seconds as the op log's `at`. A work-order path is in the cone already, yet
  needing it still adds it to the list and writes a line with `gap` false. A repeat that adds nothing appends
  nothing, but for the mending in Order below. The file outlives the folder record, so `ccwuji stats` (SPEC-cli 05)
  counts requests that are long gone. `need_records(git) -> Result<NeedLog, FolderError>` reads it, with no lock:
  `NeedLog {records: Vec<NeedRecord>, unreadable: usize}`, the records of every line that parses, in file order,
  and the count of non-blank lines that do not (a torn last line among them); a missing file is an empty log.
  Sweep leaves the file alone.
  - Order: the record's `needed` list is written first, then the line. A repeat that finds
    the path already needed appends the line only when `needs.jsonl` has none for this zone, request and path. So
    a kill between the two is mended by the repeat, and no widening is counted twice. A request name used again
    later for a new request can be undercounted by that check; a count may be low, never invented.

## WO-folders-3: copy-on-write build output
- On make, on macOS, the parent's build dir (`target/` by default; caller list) is cloned with `clonefile(2)`
  (APFS). Where clonefile is refused (another filesystem), nothing is copied and status says so: never a byte copy.
- On Windows, which has no clonefile, the build dir is copied instead; the missing clone is no refusal
  (ADR 0024). The copy takes the dir's directories and files. A link inside it (a symlink, a
  junction or any other reparse point) is never followed and is left out. The outcome is `Copied` (JSON `copied`). cli
  names it among the dirs not shared, and why: copied, since Windows has no copy-on-write clone, so it takes its full
  size on disk. The checks that come before a clone come first here too, by path as off macOS today: a dir that is not
  a plain relative path, a symlink at the dir in the parent, or a symlinked ancestor on either side is Refused; a
  parent without the dir is Absent; a folder that has it already is Kept. A copy that fails part way removes what it
  made and is Refused with the error, so a repeat copies again rather than keeping half a dir.
- On Linux, as before: every clone is Refused ("clonefile(2) is macOS only; nothing copied").
- Parents: a request folder's parent is its zone folder; cli clones on `ccwuji folder request`
  (clone_build_dirs). An attempt folder's parent is its request folder; cli does not clone for attempts yet (found
  work after 0.3.0). A zone folder has no parent named, so nothing is cloned for it (on the next review list).

## WO-folders-4: move a folder
- `move_folder_with_receipts(git, folder, old, new, saved, actor, index_tree, receipts)`: only when the caller passes
  `saved = true` (the caller
  asks snapshot's `folder_saved_state`; folders does not depend on snapshot, a sibling crate); otherwise refused
  with the next step (`ccwuji save`). The caller holds the lock.
- gitio folder_move_with_receipts, then the branch: still at `old` -> moved to `new` as one oplog op; already at `new` (join's op
  moved it) -> no second op; anywhere else -> refused (BranchElsewhere).
- An untracked file whose bytes and mode equal `new`'s entry is not in the way: gitio's folder_move_with_receipts takes it in as
  it stands (SPEC-gitio "An untracked file the move would write as it is", ADR 0067), so MoveRefused names only the
  paths still in the way. A save, join or resolve that finishes a pending move goes through over such a file, and
  so do a zone folder's move after a publish and a fill.
- `receipts`, `move_folder_with_receipts`'s argument after `index_tree` (ADR 0089): the caller's receipts matcher
  (`&dyn Fn(&Path) -> bool`, a path from the top of the working copy), as remove_set_aside's is ("Joined" below),
  passed unchanged to gitio's `folder_move_with_receipts` on every move it makes, both `index_tree` moves included.
  There is no form without receipts (ADR 0089): a caller with none passes a matcher that matches nothing. An
  untracked file in the way whose path the matcher matches is
  overwritten by `new`'s version (SPEC-gitio "An untracked receipt in the way is overwritten"), so a request
  folder whose paths leave out the receipts' folder still moves when its tool wrote a receipt there. One the
  matcher matches that `old` tracks, `new` drops and the index lacks is deleted, so the path ends absent as `new`
  says (a removal candidate, same section, ADR 0104). A fill moves
  from `base` to `base` and passes one that matches nothing.
- **The files move inside the op.** With the branch at `old`, the folder-move op is applied by
  oplog's public step form (apply_protected_with_step, no protected refs, no values) with the files-and-index move
  as its step, so `oplog` is held from the intent through the ref move (SPEC-oplog WO-oplog-1, ADR 0055). A held
  `oplog` then refuses before any file moves. A files move git refuses closes the op failed as step-refused, with
  nothing moved; that failed op is the only change from before, where nothing was logged. The move answers git's
  refusal as FolderError::Git, as given: the op log records the step-refused close and hands the step's own error
  back (SPEC-oplog WO-oplog-1; "A refused step", WO-folders-8). A kill during or after
  the step leaves the intent open, recover closes it not-moved, and the verb's repeat runs the step again: a
  folder already at `new` moves from `old` as a no-op, then the op moves the branch. The already-at-`new` case
  takes no op and no `oplog`, as before. Like every move, it takes the folder's lock (WO-folders-1, "Two locks",
  ADR 0109), since it writes the folder's files. No new oplog entry point is needed.
- `index_tree: Option<&Oid>`, a seventh argument, for the move after a resolve, where the resolved files
  differ from an index still at the old tip and git refuses. Some(t): after the checks above, the plain move (old, new)
  first; only when git refuses it, gitio set_index(folder, t), then the move (t, new), each by
  folder_move_with_receipts with the caller's `receipts` (set_index after a
  completed move would put the index back to t under files already at `new`, and git refuses). None: as above. A
  repeat at any point finishes once: an index already at `new` makes the plain move a no-op, and a kill after
  set_index is finished by the plain move or the fallback. A local edit on a path the zone changed is refused both
  times: MoveRefused with the paths, the index at t. The caller then sets the index back to `old` (SPEC-cli 03
  item 3), since t is a tree the branch never held. With None, git's refused move leaves the index as it was.
- Used by join's rebase, by resolve and after a publish.

## WO-folders-5: remove, disk, sweeps
- `remove_set_aside(git, folder, saved, refused, cap, receipts, origin, actor) -> (Removed, [SetAside])` (the name
  as built). `origin: Option<&str>` is the full ref name of the config's origin branch, `refs/heads/<origin_branch>`
  (SPEC-cli 01), which "Joined by content" reads (below). None reads as an origin branch that does not exist: the
  origin is not read and the zone alone decides, so None refuses more, never less. cli passes None for a checkout,
  whose joined reading is its parent's (SPEC-checkouts, ADR 0175), and for a request folder whose config names no
  origin (SPEC-checkouts "Configuration"; ADR 0176). Only when its branch is joined (below): worktree_remove, branch deleted, snapshot refs swept, as one op;
  a present folder is set aside (WO-folders-8) and answered, and the caller deletes its files with
  `finish_set_aside(set_aside) -> [SetAsideLeft]` once it holds no lock (step 6).
  - Removed, present or gone, carries `kept: Option<Kept>`, `Kept {ref_name: String, on: ContentOn}`,
    `ContentOn = Zone | Origin | Parent`. `Zone` and `Origin` are a request folder's; `Parent` is a checkout's
    alone, whose ref and reading SPEC-checkouts gives ("What remove keeps for a checkout", "Joined, for a checkout",
    ADR 0173, ADR 0175). For a request folder, `ref_name` is the full name of the ref that keeps the branch tip,
    `refs/wuji/dropped/<zone>/<request>/<op id>/branch`, and `on` the branch whose content joined it, when the
    branch is joined but not contained in its zone: by content (ADR 0112) or by the merge reading (ADR 0070, `on`
    Zone; Joined below), as drop keeps it; None when the branch is contained in its zone.
    cli names both (SPEC-cli 05). A repeat of a remove whose op already ran (RepeatStep::Removed) answers the same
    `kept`: `ref_name` read from that op's recorded moves, and `on` as the first run found it, which the op records
    beside its moves. The folder's kind and HEAD refusals (a zone folder, a folder off its branch) come
    first; then the repeat is found, from the done record for `folders:remove:<branch>@<tip>`, and answered from
    it, before the joined reading (Joined below), which never runs on a repeat: a repeat whose zone or origin no
    longer holds the work is never refused NotJoined. The branch read that tells Removed, Moved and Again apart
    stays; only RepeatStep::Removed is answered from the record, and Again runs the joined reading. A recorded
    `kept` with no recorded `on` (written before `on` was recorded) reads as Zone. The record covers only a worktree
    made again at that path: after a completed remove git lists no worktree there, so the path gives no branch or
    tip and remove answers NotAFolder. The first answer is the one that carries `kept`. remove_every_folder (uninit) reads no joined state: its `kept` is
    None.
  - The forms as built (ADR 0069, ADR 0070): `remove_set_aside`, `keep_set_aside` and `drop_attempts_set_aside`
    are folders' only remove, keep and drop forms, which cli calls (SPEC-cli 05); the plain forms are gone. Only
    remove_set_aside takes `receipts` and reads Joined below.
  - Never removes a folder holding unsaved work (ADR 0070). The caller passes `saved`: whether the folder's tree
    as snapshot builds it (folder_saved_state's `tree`) equals its branch tip's tree, as status reads saved
    (SPEC-cli 02). The tree is never compared with the snapshot ref, which remove deletes. The caller also passes
    folder_saved_state's `refused` and the cap as they are. remove applies the rule: `saved` false or any refused
    file is NotRemovedUnsaved, naming the files and the cap. So a folder with no snapshot yet (a request that saved
    nothing), or one whose files a join moved after its last snapshot, is saved when its files equal its branch
    tip. A folder that is gone or unreachable, and the teardown's order: WO-folders-8.
- **Joined** (ADR 0070). The branch is joined when its tip is an ancestor of the zone tip, as before. When it is
  not, because the zone was rewritten under it (after_publish, a squash's new order), it is joined when the zone
  already holds what the request's own commits change. That is read from git's merge (gitio merge_tree) of the
  request tip into the zone tip, with merge attributes from the zone tip. The merge starts from the base the
  request's own commits start at, read as join reads its replay range (SPEC-join WO-join-2): the later of the
  record's base and merge_base(zone tip, request tip), or merge_base alone when the record's base is not an
  ancestor of the request tip.
  - The branch is joined when every conflicted path is a receipt path, and the merge's tree equals the zone tip's
    at every path that is not one. Anything else is NotJoined, as before, with nothing changed.
  - `receipts` is the caller's matcher, a predicate on paths, built from the config's `receipts` as join's is
    (SPEC-join WO-join-1 "Receipts"). folders takes no patterns. A receipt is rewritten by its tool after every
    move, so the request's own receipts are not work the zone lacks: a later run's receipt replaces them.
  - No remembered resolution is read. The merge writes tree objects only, and nothing names them.
  - A request whose lines later work rewrote, or whose added files later work removed, reads as not joined. It is
    refused, and nothing is lost.
  - sweep_refs keeps ancestry alone: it runs unasked over every branch, and reads no merge.
  - **Joined by content** (ADR 0112). Each of the zone branch and the origin branch is read on its own. The request
    is joined by content on one when every commit of the request branch since its base has a patch-id equal to one
    on that branch since the request's base, or when the request branch tip's tree, restricted to the paths the
    request branch changed, equals that branch's tip tree at those paths. A changed path that is a gitlink or a
    folder on either side never counts as equal, so such a request is not joined by content. An origin branch that does not exist is
    not read: the zone alone decides.
    A request branch that shares no history with the branch read (no merge base, as with a branch remade as a root
    commit by `git commit` on an unborn HEAD) is never joined by content on it, even when the files match. With no
    shared history the request's own changes cannot be told apart from the whole tree, so it is refused and
    nothing is lost (ADR 0112, amendment 2026-12-24).
  - **Order.** Contained in the zone first (Kept None); then by content on the zone (`on` Zone); then by content on
    origin (`on` Origin); then the merge reading above, on the zone only (`on` Zone). The first that holds answers. Only a
    contained branch goes with nothing kept, in remove as in drop.
- **Drop** (ADR 0071). `drop_request_set_aside(git, folder, saved, refused, cap, receipts, actor) -> (Dropped,
  [SetAside])` removes a request folder whether or not its branch joined, and keeps under
  `refs/wuji/dropped/<zone>/<request>/<op id>/` what remove would otherwise lose:
  - `branch`, at the request branch's tip, when the branch is not contained in its zone: not joined, or joined by
    content (on the zone or on origin) or by the merge reading (Joined above), as remove keeps it;
  - `snapshot`, at the snapshot ref's commit, when the folder is present and `saved` is false. The caller takes the
    folder's snapshot (snapshot_folder, its own op, under the same lock) just before, so that commit holds the
    folder's files. A snapshot's first parent is the HEAD it was taken on, which a later move of the branch leaves
    behind, so the branch tip is kept by its own ref.
  - `snapshot` too when the folder is gone and its snapshot ref's tree differs from the branch tip's tree (ADR 0072),
    both read as remove reads them (WO-folders-8).
    A gone folder has no files and no saved state to read, but its last snapshot can hold work that never reached
    the branch, since a snapshot saves to a hidden ref. A gone folder with no snapshot ref keeps none, and nor does
    one whose snapshot's tree equals the branch tip's, since the branch then holds all the snapshot does.
  - A branch contained in its zone whose folder is saved, or gone with no snapshot to keep, keeps nothing: it is
    remove's, answered as Dropped with no refs.
  - Kept or not, one folder-drop op creates the kept refs (old absent), deletes the request branch and the
    snapshot ref, and tears the folder down in the teardown's order (WO-folders-8), set aside when present.
  - The set-aside step's changes refusal (WO-folders-8 "Set aside": status_paths' changed, untracked or conflicted
    paths) is not asked of a drop: what the files hold is in `snapshot`, and a snapshot leaves out only what save
    never saves (build folders, ignored paths). So a folder mid-resolve drops as it stands (ADR 0071 "Not taken",
    ADR 0072).
  - Refused as remove refuses, with nothing changed: a file the cap refused (NotRemovedUnsaved, since it is in no
    snapshot), a zone or attempt folder, attempts remaining, an unreachable folder, a missing branch. A present
    folder with `saved` false and no snapshot ref (the caller took none) is NotRemovedUnsaved too, since nothing
    would keep its files. A path that is not a Wuji request folder is
    FolderError::NotAFolder, its reason naming why: git lists no worktree there, git keeps no admin folder for it,
    it has no folder record, or its record names no request. The HEAD refusals that drop shares with remove are
    answered the same way.
  - Not dropped, with nothing changed, while an open request folder's record names this request as a partner
    (WO-folders-7). That is an answer, not a FolderError, so cli's matches on FolderError stand: Dropped is
    `Kept {branch, snapshot}`, `Nothing` (contained in its zone, and saved or gone with no snapshot to keep: remove's) or
    `PartnerOf {folders}`, naming each. Every request folder git lists counts, whatever its presence: a gone
    one's record and branch stand. Dropped, this request's branch would be gone, and that request's next join would read the partner as its zone's tip
    (SPEC-join WO-join-6, `joined or gone`), so this request's work would leave its base unannounced. The next step
    is `ccwuji folder release` of each present one, or dropping it first (a gone one only so).
  - A paused join is no refusal. Its state lives in the folder's git dir and goes with the folder, and the request
    ref has not moved since the pause; the files resolve wrote are in the snapshot.
  - Wuji checks no role: dropping is the harness's call, as remove is, and the op names the actor.
- **Forced remove** (ADR 0112, SPEC-cli 05 `folder remove --force`). `force_remove_set_aside(git, log, fs, folder,
  actor, wait) -> (Dropped, [SetAside])` refuses nothing for the folder's state. The caller takes a snapshot first
  when the folder is present and not saved. One op then keeps what refs there are, removes the branch and the
  snapshot ref, and tears the folder down as drop does, set aside when present:
  - A request or attempt folder keeps its branch tip, when the branch exists, at
    `refs/wuji/dropped/<zone>/<request>/<op id>/branch`, and its snapshot ref's commit (`refs/wuji/snap/...` or an
    attempt's try snapshot), when there is one, at `.../snapshot`. It keeps them whether the folder is present or
    gone and whether or not it was saved. Whatever is there is kept, since nothing is judged.
  - A zone folder keeps only its branch tip, at `refs/wuji/dropped/zone/<zone>/<op id>/branch`. It has no snapshot ref.
  - A checkout keeps its branch tip at `refs/wuji/kept/<branch name>/<op id>/branch` and its snapshot ref's commit
    (`refs/wuji/checkout-snap/<branch name>`) at `.../snapshot`, on the same terms as a request folder
    (SPEC-checkouts "What remove keeps for a checkout", ADR 0173). Every other removal that keeps a request folder's
    ref keeps a checkout's under the same prefix.
  - The answer is `Dropped::Kept {branch, snapshot}`, each Some when that ref was kept: `branch` None when the
    branch was missing. It is `Dropped::Nothing` when neither was there. It is never PartnerOf.
  - With the branch missing, the op deletes only what exists and tears the folder down. An op that closes Failed is
    refused as remove refuses one (RemovedRefsLeft), and a Repeated op as RefMoved, naming the branch and where it is.
- **Dropped refs are kept.** sweep_refs never takes one. `disk` reports them in their namespace. One goes only by
  name, as an extra ref of sweep_refs: the only refs under `refs/wuji/` that the extra refs accept are those under
  `refs/wuji/dropped/` and `refs/wuji/kept/` (a removed checkout's, ADR 0173), which are kept the same way.
- **Tests** (ADR 0071, ADR 0072). ZIT (folders zone): an unjoined, saved request folder is dropped, its branch tip
  kept at `.../branch`, its branch and snapshot ref gone, its files gone after finish_set_aside; with `saved` false
  after a snapshot, `.../snapshot` holds that commit too; a joined, saved folder keeps nothing; a folder that another
  request's record names as a partner is PartnerOf with nothing changed; a folder paused on a conflict is dropped;
  a gone, unjoined folder keeps its branch tip; a gone folder whose snapshot ref's tree differs from its branch tip
  keeps that snapshot at `.../snapshot`, joined or not, and one whose snapshot equals the tip keeps none; a folder
  holding a change only git's status sees is dropped, where remove refuses it; sweep_refs leaves a dropped ref, and
  deletes it when named.
- **Tests** (ADR 0070).
  - ZUT: the joined decision as data, from the conflicted paths and the paths that differ from the zone tip's tree,
    against the receipts matcher.
  - ZIT (folders zone), in a throwaway repository with a receipts matcher for one folder:
    - a request is joined, then its zone is rewritten under it: the zone's tree on a new commit, with the request's
      commits not beneath it, and a later commit replacing the request's receipt file. The request is removed, and
      so is the same request after its folder was deleted by hand (removed as gone);
    - the same request after a later commit rewrote one of its own lines is NotJoined, with nothing changed;
    - a request holding a file the zone lacks is NotJoined, with nothing changed.
- `disk()`: per folder (files, build dir), the store (objects counted once), refs by namespace; what a sweep frees.
  disk lists every worktree with a Wuji record, prunable ones included, reading a prunable one's record from its
  `admin_dir` (WO-folders-8). It runs folder_presence on each and answers each Gone or Unreachable one as skipped,
  with why and with its record, so cli can name the step for its kind (SPEC-cli 05). A folder folder_presence calls
  Present whose contents disk then cannot read (a folder with mode 000, say) is skipped the same way, as a third kind, Unreadable, with the system's error text as why and its record, so
  the report never stops for one folder. That why is measure_tree's error text, which begins with the path of the
  entry that failed (SPEC-api FileSystem `measure_tree`, ADR 0157). The entry may be the folder itself, so a line
  that names the folder may show its path twice, as built. A git failure is still disk's error, and so is a record that cannot be read
  (WO-folders-8 "Three answers"). Every other verb still skips a prunable folder silently, as WO-folders-8 "Using a
  folder is unchanged" says.
  - The wave 3 form is `disk(git, fs, now, idle_days, zones, extra_refs, protected) -> Result<DiskReport,
    FolderError>`. Its answer, as built:
    - `DiskReport { folders: Vec<FolderDisk>, skipped: Vec<SkippedFolder>, store_bytes: u64, refs: Vec<(String,
      usize)>, sweep: SweepEstimate }`, where `refs` is each ref namespace with its count;
    - `FolderDisk { path, record, volume: Option<u64>, files_bytes, build_bytes, newest: Option<u64> }` for each
      measured folder. `volume` is the volume its record names (None when the record names none), so a caller can
      read its presence as disk did;
    - `SkippedFolder { path, record, kind: SkipKind }` for each skipped one, with `SkipKind` one of `Gone {
      evidence }`, `Unreachable { why }` and `Unreadable { why }`.
    - `record` in both is a wuji-types `ListedRecord { Folder(FolderRecord), Checkout(CheckoutRecord) }` (ADR 0167),
      the type listed_wuji_folders answers each folder with, so disk and sweep report checkouts (SPEC-checkouts,
      ADR 0163).
  - What a sweep frees is figured from disk's own visit to each folder. A caller's later read that finds a measured
    folder gone or unreachable (folder_unsaved below) moves that folder to the skipped list in its own report but
    does not change the figure, which stays an upper bound. cli's disk asks for a plain sweep's figure, the refs
    part, so no folder's bytes are in it (SPEC-cli 05).
  - `folder_unsaved(git, fs, folder, volume) -> Result<UnsavedOrSkipped, FolderError>`: one folder's unsaved work,
    for a caller's report (cli's disk reads it for each folder disk measured). It reads the folder's presence first,
    as folder_presence does, with the volume its record names. A folder not present is `Skipped`. A present one is
    counted from gitio status_paths: `UnsavedCounts { tracked, untracked }`, `tracked` being the changed paths plus
    the conflicted ones, and `untracked` the untracked files. A rename counts as two paths, since status runs with
    no renames, and an ignored file counts in neither. A status that fails is followed by a second presence read: a
    folder gone or unreachable by then is `Skipped`, and a present one is FolderError::Git with git's error.
  - `UnsavedOrSkipped` is `Counts(UnsavedCounts)` or `Skipped(SkipKind)`, and its Skipped kind is only ever Gone or
    Unreachable. It carries a SkipKind, not a Presence, so no caller meets a present folder among the skipped.
- `sweep_build(idle_days)`: build dirs of folders untouched that long (measure_tree's newest: the newest mtime of
  any entry in the folder, file, folder or link, build dir included).
  - A folder sweep_build cannot measure (its files' or its build dir's measure_tree answers an error) is left as it is, with
    the system's error text, and the sweep goes on to the rest, as disk skips it as Unreadable. Its build dir is
    not removed, since its age is unknown. SweepBuildOutcome gains `unreadable: Vec<(PathBuf, String)>`, each such
    folder with why, in the order the folders are listed. The why begins with the failing entry's own path, as
    disk's Unreadable why does. Reading or removing a build dir still fails the sweep with
    FolderError::Io, as before.
- `sweep_set_aside(common)`: the files of folders a teardown set aside and did not finish deleting (WO-folders-8
  "Set aside", ADR 0069).
- `sweep_refs(git, actor, extra_refs, protected)`: snapshot refs of closed requests; a joined `req/` branch with no worktree,
  with its snapshot ref; and `extra_refs`, the full names the caller passes. t3code's checkpoint refs come
  in that way: Wuji knows no t3code prefix and maps no checkpoint to a request; the caller (Forge, which records
  each checkpoint ref against its order) names them. An extra ref under `refs/heads/`, `refs/wuji/` (but
  `refs/wuji/dropped/`, ADR 0071, and `refs/wuji/kept/`, ADR 0173) or `refs/remotes/`, is refused; an absent one is skipped. folders holds no
  protected list: the caller supplies `protected` (SPEC-oplog WO-oplog-2) and every deletion goes through oplog's
  protected apply, which refuses a protected ref.
  Then gitio maintenance.
- `disk()` reports what a sweep would free as "up to <n>": an upper bound, since gitio's `rev-list --disk-usage`
  overcounts objects shared below the walk's boundary.

- **remove_every_folder(git, actor) -> (Vec<(PathBuf, Removed)>, Vec<SetAside>)** (ADR 0096, for `ccwuji uninit`,
  SPEC-cli 09). It takes out every folder with a Wuji record: attempts first, then requests, then zones, each by the
  teardown's order (WO-folders-8). That means unlocked in git, the worktree entry and its Wuji records removed,
  present files set aside, and gone folders handled as remove handles them. A folder's build output, cloned or
  copied into it (WO-folders-3), lives inside it and is set aside with it. It answers one `(path, Removed)` per
  folder, in removal order. It deletes no branch and no ref: cli's next step deletes them all in one transaction.
  It is one folder-remove op per folder, in the op log the state's deletion then removes, so a kill part way leaves
  a log a repeat can recover. It is built from the teardown's pieces, not remove_folder, which deletes refs and
  refuses zone and attempt folders.
  - It checks nothing itself. The caller has already refused every folder with work left (SPEC-cli 09 check 1):
    present folders read as remove reads saved, and the folders `uninit_folder_checks` below names. A folder whose
    worktree git cannot remove is a failure (exit 5), naming it, with the folders already removed staying removed.
  - It reads every folder's presence (WO-folders-8) before anything moves. One that is Unreachable then is refused,
    FolderUnreachable naming it and why, with nothing removed, as remove refuses it.
  - The caller deletes the set-aside files before it deletes Wuji's state, which holds their set-aside files
    (SPEC-cli 09 step 2). On success it runs finish_set_aside with the answered list, then `sweep_set_aside(common)`,
    which finds any an earlier run, remove or sweep left. On failure it runs `sweep_set_aside(common)` alone, since
    the error carries no list: every folder-remove op, the failing one's included, has closed by then, so the sweep
    finds every folder this run set aside. The failing folder itself is not among them: its refusal renamed it back
    and removed its file ("Set aside" below).
- **uninit_folder_checks(git) -> Result<Vec<FolderLeft>, FolderError>** (ADR 0096). This is the read for SPEC-cli 09
  check 1 that no file can answer. It reads every folder with a Wuji record by its presence (WO-folders-8) and changes
  nothing. Two findings:
  - `FolderLeft::GoneSnapshot { path, snapshot_ref, snapshot }`: a gone request, attempt or checkout folder whose
    snapshot ref (`refs/wuji/snap/...`, `refs/wuji/trysnap/...` or a checkout's `refs/wuji/checkout-snap/<branch
    name>`) holds a tree its branch tip lacks. The snapshot's tree is compared with the tip's tree as remove's gone
    check compares them (ADR 0072). That comparison is all uninit shares with remove: it only reads, and refuses
    nothing for where a folder's HEAD points. A request or attempt folder's tip is its HEAD as git lists it. A
    checkout's tip is the tip of its record's branch, from its CheckoutRecord, never its parent: its saved commits
    are on its branch, which uninit does not delete, and what uninit would lose is the snapshot ref
    (SPEC-checkouts). Its last snapshot may hold work no branch keeps. cli then applies SPEC-cli 09's "held
    elsewhere" to `snapshot`. A folder with no tip to read (a request or attempt folder whose HEAD git lists as all
    zeros, or a checkout whose record's branch no longer exists) has any snapshot it holds named here.
  - `FolderLeft::Unreachable { path, why }`: a folder whose presence is Unreachable. Its files cannot be read, so
    whether it holds work cannot be told.
  A present folder is not read here: cli reads it with snapshot's folder_saved_state, since folders does not depend
  on snapshot. Joins are not read either: SPEC-cli 09's checks 2 to 4 cover them.

## WO-folders-6: attempt folders
- Names (git cannot hold an attempt branch under the request branch's own name): attempt branch
  `try/<zone>/<request>/<k>` under refs/heads; attempt snapshots `refs/wuji/trysnap/<zone>/<request>/<k>`.
  The folder record gains kind Attempt with its number.
- Each request or attempt cut writes `branch.<branch>.ccvcslibParent = zone/<zone>` in the store's config, and the
  op that deletes the branch removes it. It is never an upstream: no `branch.<branch>.remote` or `.merge` is
  written (creator #16247, Orc #16249). The key is written after the branch exists and removed after it is
  deleted, outside the op log, so recover does not touch it: a kill can leave a key on a gone branch, which nothing
  reads, or a branch with no key, whose lineage falls back to `ccvcslib.trunk` (Orc #16262). uninit, which deletes
  Wuji's branches, removes their keys too (SPEC-cli 09).
- `make_attempts(request, n)`: n folders on those branches from the request's tip, under the folders lock, as
  make_request_folder. When a later attempt's store step refuses after earlier attempts were made, that refusal is
  the answer, and it carries every checkout failure (a sparse_set's, a refill's) of the attempts already made, in k
  order, each with its attempt. None is dropped, and each is reported with the refusal (Coord-folders #17977).
  That answer, AttemptsStopped, also carries `made: u32`, the number of attempt folders made before the refusal,
  those whose checkout failed included, so the caller knows whether anything changed.
  - AttemptsStopped is `{ refusal: Option<FolderError>, checkouts: Vec<(u32, FolderError)>, made: u32 }`. When
    every store step finished and only checkouts failed, `refusal` is None and `made` is n: every attempt folder
    stands, each listed failure with its attempt k.
  - `refusal` holds one error. When a store step refused and releasing the folders lock then failed too, it holds
    the store step's refusal. It holds the release's error only when no store step refused. It holds the lock's
    error when the lock could not be taken, and then nothing was made. The checkouts of the attempts already made
    run whatever `refusal` holds, so a failed release never leaves a made attempt folder unchecked-out.
- `keep_set_aside(k)`: the caller holds the lock, has run recover, and passes `saved` for every attempt to be
  dropped (snapshot folder_saved_state's sense). Any dropped attempt unsaved: refused before anything is touched,
  naming it. Otherwise: the dropped worktrees and try-k's are set aside (WO-folders-8; no force), then one op moves
  the request branch to try-k's tip and deletes every try branch; the op key makes a repeat finish a killed run.
  The caller then moves the request folder (move_folder_with_receipts's "already at new" case).
- `drop_attempts_set_aside(request, saved)`, for a set nobody keeps: the same lock, recover and `saved` rule, for
  every attempt. Any unsaved: refused before anything is touched, naming it. Otherwise the attempt worktrees are
  set aside (WO-folders-8; no force), then one op deletes every try branch; the request branch does not move.
- An attempt with a try branch and no folder is no refusal (ADR 0084): the caller passes it saved, with or
  without a trysnap ref and whatever that ref's tree. Its files are already gone, so nothing unsaved is left to
  lose. keep_set_aside and drop_attempts_set_aside treat it as any dropped attempt. Their op deletes its try
  branch, recording the tip it deletes, and its trysnap ref, when it has one, stays until the request closes
  (below). So only an attempt folder can be unsaved, and AttemptsUnsaved names each by its path. The next step
  is the caller's (SPEC-cli 05 keep and drop).
- An orphan attempt folder (its try branch gone; HEAD unborn, so git refuses a no-force remove):
  `remake_orphans(request)`, under the caller's `join-<zone>` and recover, setting each folder's index under that
  folder's lock, which it then releases, and then taking `folders` for that folder's branch op ("Two locks", ADR
  0109; Coord-folders #15664). A kill between the two leaves the folder an orphan still, which the repeat re-makes:
  for each orphan of the request, with T its trysnap
  commit and P T's first parent, R = commit_tree(T's tree, [P]), message `<request>: attempt <k> re-made from its
  snapshot`, carrying P's Wuji-Change-Id, Wuji-Request and Wuji-Zone when P names this request and zone,
  else no trailers; set_index to that tree; one op re-makes the try branch at R; files untouched.
  `remake_orphans(git, log, fs, zone, request, actor, wait) -> Result<Vec<PathBuf>, RemakeStopped>`. Ok holds
  the folders re-made, in the order it re-made them, and is empty when no attempt folder is an orphan; a repeat
  changes nothing. Any error, a busy lock included, is Err(`RemakeStopped { remade, error }`), a public struct in
  folders beside remake_orphans (Coord-folders #15743). `remade: Vec<PathBuf>` holds the folders whose branch op
  succeeded before it stopped, in order; it is empty when the first fails. `error: FolderError` is what stopped it;
  no FolderError variant is added. Every orphan is read and checked before any folder is touched, so a refusal
  below always has `remade` empty. A folder whose index was set and whose branch op did not run is not in `remade`:
  it is an orphan still, which the repeat re-makes. No trysnap ref or a parentless T: refused, naming the folder;
  next step: copy out anything wanted, remove it by hand. The cli runs it first, then reads folder_saved_state for every
  attempt, then calls keep_set_aside or drop_attempts_set_aside. A re-made attempt is ordinary and may be kept. Both
  refuse an orphan they still meet (OrphanAttempt, naming it), before anything is touched.
- `remove_set_aside` of a request folder refuses while a try branch or attempt folder of that request remains
  (AttemptsRemain), next step keep or drop the attempts (SPEC-cli 05).
- `attempts_left(git, zone, request) -> Result<Vec<String>, FolderError>` (ADR 0047, ADR 0049): what of the
  request's attempts remains, read as remove reads it. That is each try branch `refs/heads/try/<zone>/<request>/<k>`
  with a canonical k, by full name, then each attempt folder whose branch is gone (an orphan), by its path as
  display text. It is empty when nothing remains, and a git error listing the refs or the worktrees is Git. It
  moves nothing and takes no lock. remove's AttemptsRemain is built from it, and cli's `absorb` and `folder release`
  refuse on it (SPEC-cli 02, 05), so all three count an orphan folder alike. attempts_of, which reads try branches
  only, is unchanged.
- Dropped attempts' snapshot refs stay until the request closes, so a drop can be recovered; sweep_refs sweeps
  `refs/wuji/trysnap/` of closed requests with the rest.

## WO-folders-7: a request on its partners' merge
- Types `RequestPartner {zone, request: Option<String>, tip}` and `RecordedBase {base, partners}`, field for field
  join's Partner and RequestBase (SPEC-join WO-join-6; `request` names a request partner, ADR 0047); FolderRecord
  itself is unchanged. A partner's request counts in the repeat's "other partners" as its tip does.
- `make_request_folder_on(setup, zone, request, paths, &RecordedBase)`: make_request_folder's lock and checks, with
  the branch, the folder's HEAD and the record's base all at `base.base`. `{zone tip, []}` is make_request_folder,
  answer for answer. Repeat: same base and partners refills, no op; another base is BranchExists; same base, other
  partners (tip, order or count) is DifferentFolder. A record with no partners asked again with `{zone tip, []}`
  refills as a plain make does.
- `read_recorded_base(git_dir) -> Result<Option<RecordedBase>, FolderError>`: None with no record; a record without
  the key reads as empty partners; a record that does not decode is an error, never None.
- `rewrite_request_base(git, folder, &RecordedBase)`: the caller holds `join-<zone>`; rewrites base and partners
  only, moves no ref; the caller then moves the folder. Refused on a zone or attempt folder or with no record.
  `{zone tip, []}` removes the key.
- On disk: `"partners":["<zone>:<40-hex tip>",...]`, after "parent" and "volume", in the given order, written
  only when there are partners, so a record without them is byte for byte as before. The decoder refuses it on a zone or attempt
  record, an empty array and a malformed item. `need` keeps it. A request partner's item is
  `"<zone>/<request>:<40-hex tip>"` (ADR 0047); names hold no `/` or `:` (check_name), so the two forms never meet.

## WO-folders-8: gone is not unreachable (ADR 0046)
A folder that cannot be reached now is not a folder that is gone. Whether a folder can be used and whether it may be
torn down are separate questions. Only the second removes anything, and only on evidence.
- **Three answers.** `folder_presence(fs, worktree) -> Result<Presence, FolderError>`, for a worktree git lists.
  It reads the record and the folder through `fs` and asks git nothing, since the caller already read the entry
  from git's list, so it takes no `git`: the unused `_git` argument it was built with goes.
  An entry with no `admin_dir` or no Wuji record (the main working copy among them) is NotAFolder, a record that
  cannot be read is Io, and one that does not decode is Record: those are faults of the store's own files, not of
  the folder's reach, so they are errors and never Unreachable. For an entry with a record, the Presence is:
  - `Present`: its root answers lstat as a folder.
  - `Gone {evidence}`: its root's lstat answers not found, and the nearest ancestor of the root that answers lstat
    is on the volume the record says the folder was made on. The walk up stops at the first ancestor that answers;
    any answer but found or not found on the way is Unreachable. The evidence is the record's volume, that
    ancestor's path and its volume.
  - `Unreachable {why}`: anything else. That is an error other than not found (permission, I/O), no ancestor that
    answers, an ancestor on another volume (the folder's volume is not mounted, or came back under another
    identity), or a record with no volume (a folder made before this order). It is never taken as gone.
  - Using a folder is unchanged: a verb skips a folder that is not present, as gitio's `prunable` lets it.
- **The volume.** make reads the volume of the folder it made and writes it in the record: `st_dev` on Unix; on
  Windows the volume serial number, from GetFileInformationByHandle on the folder opened with
  FILE_FLAG_BACKUP_SEMANTICS (SPEC-platforms "Portable by design"). On disk `"volume":"<decimal>"` after "parent".
  A record without the key decodes with no volume.
- **git never prunes a Wuji folder on absence alone.** git prunes a worktree's entry when its folder is missing
  (`git worktree prune`, and gc's own run of it, which both sweep's maintenance and git's automatic gc start), and
  it cannot tell gone from unreachable. So make writes git's lock file, `locked` in the folder's git dir, holding
  `ccwuji folder` (gitrepository-layout's lock, the file `git worktree lock` writes), and git leaves a locked entry
  alone. Every Wuji teardown (remove_set_aside, sweep, keep_set_aside, drop_attempts_set_aside) deletes that file
  just before git removes the worktree, and writes it back when git refuses. A folder made before this order has no lock file, and git may
  prune it as before.
- **remove** (WO-folders-5). Present: as before. Gone: no files remain to check, but the last snapshot may hold work
  the branch lacks (ADR 0074). When the snapshot ref exists and its tree differs from the branch tip's tree, remove
  refuses with NotRemovedUnsaved (no refused files, no new variant, so cli's matches stand), nothing changed; the
  drop keeps that snapshot (WO-folders-5 "Drop"). Both trees are read with gitio's `tree_of` (SPEC-gitio), which
  reads no message, author or committer, so a commit that is not UTF-8 compares as any other; the drop and
  sweep_refs compare the same way. Otherwise the record and the lock file are found at the entry's
  `admin_dir` (SPEC-gitio worktree_list), since the folder cannot be asked; the branch must be joined as for a
  present folder, and then the teardown below runs.
  Unreachable: refused (FolderUnreachable, naming the folder and why), nothing changed.
- **Never taken as gone, in every other verb** (ADR 0147). Remove's rule holds wherever a folder or a folder's
  path is read before a change:
  - keep_set_aside and drop_attempts_set_aside read each attempt folder's presence for its teardown before
    anything moves. An Unreachable one is refused, FolderUnreachable naming it and why, nothing changed (as
    built).
  - remake_orphans reads each orphan's presence with the rest of its checks, before any folder is touched. An
    Unreachable one is refused: `RemakeStopped { remade: [], error: FolderUnreachable }`, nothing changed. A Gone
    one is handled as built.
  - make's check of what is at the folder's path: an answer of the entry read other than found or not found
    (permission, I/O) is FolderError::Io naming the path, nothing made. It is never read as nothing there.
- **sweep_refs.** Every worktree git lists keeps its branch, whatever its presence, as before, with one exception:
  the picks count the branch of each listed Wuji folder that is Gone and joined as free, so its branch and snapshot
  ref are picked with the rest, in the one folder-sweep-refs op, and the op's step tears those folders down (the
  order below) before the refs move. The step takes them in turn and stops at the first whose removal git refuses;
  its error names that folder, the op closes failed with no ref moved, and the next sweep finishes the folders
  already torn down by the ordinary rule, since their branches then have no worktree. Each Unreachable folder is
  answered by name with its why, and nothing of it is touched. A Gone, joined folder whose snapshot ref's tree
  differs from its branch tip's is not counted free, as remove refuses it (ADR 0074): its entry, branch and snapshot
  ref stay, and it is answered by name in SweptRefs' `held` [{path, why}], an added field, with why `its last
  snapshot holds work its branch lacks`. The trees are read with gitio's `tree_of`, as remove reads them, so a
  commit that is not UTF-8 compares as any other. A gone, joined folder whose snapshot ref's tree, or the branch
  tip's read to compare with it, git cannot read (a missing or broken object) is held alike, with gitio's error as
  its why (ADR 0081). The sweep goes on with the rest. `HeldFolder::reason(&self) -> HeldReason`
  (as built) tells the two apart without a caller matching the text: `HeldReason` is `SnapshotHoldsWork`, or
  `Unreadable(String)` carrying gitio's error. It is read from `why`, which folders writes from the same text, so
  `held` keeps its fields and its JSON [{path, why}]. A folder with no snapshot ref reads no tip:
  there is nothing to keep, its branch is joined, and it is torn down as before.
- **Which folder.** A gone folder cannot answer for its repository, so the caller's git is the store of the
  repository the verb runs in. The entry is the `worktree_list` entry whose root equals the given path made
  absolute and read as gitio reads a relative `gitdir` (the longest existing prefix canonicalized, the missing rest
  as given); its `admin_dir` holds the record. No such entry is NotAFolder, as before.
- **The teardown's order** is fixed and journalled:
  1. the op's intent is written, its values naming each folder with `present` or `gone`, for a gone one the
     record's volume and the ancestor's path and volume, and for a present one the path it is set aside to;
  2. and 3., per folder, as built:
     - a present folder named for setting aside: git's refusals are asked, its set-aside file is written and its
       root renamed (below); only then does the lock file go, and gitio worktree_remove without force removes its
       entry, the root being gone. Until the lock file goes, git leaves the entry alone though its root is missing;
     - any other folder (gone, removed in place, or one a set-aside falls back from): the lock file goes, then gitio
       worktree_remove without force, which for a gone one removes only its entry;
  4. the refs move in the op's transaction;
  5. the op closes;
  6. once the verb holds no lock, the files of each folder it set aside are deleted (below).

  - **A remove git leaves part done** (ADR 0181). git's worktree remove can fail after it has
    deleted the folder's admin dir, or part of it, on a file it cannot unlink (one in use, or one it may not delete).
    The lock file is written back only into an admin dir that still holds its `gitdir` file. folders never creates
    the admin dir and writes nothing into one without `gitdir`: git lists no worktree whose admin dir lacks it, so
    an admin dir holding `locked` alone hides the folder from git's list and from every Wuji verb (folders #28076).
    When git's remove fails and the admin dir is gone or holds no `gitdir` file, the step writes nothing and its
    error is `FolderError::PartlyRemoved { path, left }`. `path` is the folder's path as it stands, and `left` holds
    the entries directly under it, `.git` among them, sorted. When that listing fails, the error is still
    PartlyRemoved, with `left` empty, never Io: git has dropped the entry either way, and that is what the answer must
    carry. When whether the admin dir holds `gitdir` cannot be read (an error other than not found), folders writes
    nothing back and git's refusal stands as the step's error: an entry it cannot see is neither rebuilt nor named
    gone (Orc #28215, Kong #28214).
    The op closes step-refused, so no ref moves: the branch and its snapshot ref stand, and a joined branch with no
    worktree goes in a later sweep as before. cli answers exit 5, outcome `failed`, the line `<path> was partly
    removed: git removed its worktree entry and left <left, comma-joined>` (with `left` empty, `<path> was partly
    removed: git removed its worktree entry, and what it left there could not be listed`), then `its saved work is in
    its branch, but files git ignores or the snapshot leaves out are in no commit, and some may be left there`.
    The owner is `whoever holds files in <path> open, or may delete them`, and the next is `copy out of <path> any
    file you still need, then delete it by hand (git no longer lists it as a worktree) and run ccwuji sweep`. Remove
    refused unsaved work before the teardown, so the branch holds every tracked and untracked file the folder
    held. What the refs cannot vouch for is the ignored and left-out files, and the next sends the reader through
    them first (Director #28084).
    - These words are the error's, and this is their one place: SPEC-cli gives none of its own. cli gives them
      wherever it meets PartlyRemoved, in remove, keep and drop, a checkout's remove, uninit's teardown and sweep
      alike. They come after the lines the verb already gives for what moved before it (uninit's guard-hooks line,
      sweep's deleted refs), and the next is never a repeat: no rerun finishes a removal git left half done (cli
      #28165).
    - In a set-aside teardown ("Set aside", below) git's remove ran with the root already renamed, so it deleted
      none of the folder's files. The folder is renamed back and its set-aside file removed, as for any refusal
      after the rename, so no sweep deletes what it holds: Wuji deletes no file git refused, and the ignored and
      left-out files in it are in no commit. `path` is then the folder's own path. A rename back that fails still
      removes the set-aside file, and the error is still PartlyRemoved, its `path` the set-aside path, since that
      is where the folder stands (Orc #28095).

  Steps 2 and 3 are the step of oplog's `apply_protected_with_step` (SPEC-oplog WO-oplog-1). A repeat finishes a
  kill at any point: the folder is then found gone, with evidence, or its entry is already removed, and its joined
  branch, now with no worktree, goes in the next sweep as before.
- **Set aside** (ADR 0069). Deleting a folder's files takes as long as the folder is large, so step 3 never
  deletes a present folder's files under the op log's lock, in remove_set_aside, keep_set_aside and
  drop_attempts_set_aside alike. In the step,
  before anything moves:
  - git's refusals are asked first, since git asks none of them of a folder that is no longer there. A folder with
    changes against its commit (gitio status_paths: any changed, untracked or conflicted path) is refused, naming
    the paths, as git's remove without force refuses it: the step's own error, FolderError::MoveRefused {path,
    paths}, as built. A folder whose index records a nested repository (gitio
    nested_pins) or whose git dir holds `modules` is not set aside: git's remove runs on it in place, as before,
    and refuses one holding a submodule. `modules` counts when it is found through links too: the check follows a
    link to its target up to 40 times on every platform, a loop guard that copies no OS's limit. A link whose target
    is missing, or a chain still a link after 40 follows, counts as no `modules`.
  - The set-aside path is a sibling of the folder's root, `.<root's name>.wuji-set-aside.<name>`, where `<name>` is
    unique to this teardown and chosen before the intent, so it is on the root's volume. A file
    `<common>/wuji/set-aside/<name>` is written first, holding the op's id and its key, the folder's path and the
    set-aside path. Then the root is renamed to that path. A rename that fails (a root that is a mount point, a Windows folder
    in use) is no refusal: the file goes, and git's remove runs on the folder in place, as before.
  - A refusal before the rename touches nothing, the lock file included. One that comes after it (git's remove of
    the entry failing) writes the lock file back, as git's refusal always does, renames the folder back and removes
    the file: nothing moved, nothing set aside. When the admin dir no longer holds `gitdir`, nothing is written back
    and the answer is PartlyRemoved ("A remove git leaves part done", above). A rename back that fails still removes the file, so no sweep deletes
    a folder whose entry stands, and is Io naming the set-aside path.
  - An op that closes Failed after its step ran (a ref not where it was read: RemovedRefsLeft, AttemptRefsLeft)
    deletes nothing in step 6. The folders it set aside keep their files and set-aside files, and sweep_set_aside
    deletes them, their op being closed.
  - Step 6 deletes the set-aside folder, never following a link out of it, and then its file. A path already gone
    counts as deleted. A deletion that fails leaves both: the teardown stands, the verb names the path and why, and
    sweep deletes it. A kill after the rename leaves the folder gone from its path, with evidence, so a repeat
    removes it as gone, and sweep deletes the files set aside.
  - `sweep_set_aside(common) -> SetAsideSwept {deleted, left}`: for each file under `<common>/wuji/set-aside/`
    whose op has no open intent (oplog open_intent with the file's op id: open_intent takes an op id, and a key
    names no one op, since a repeated remove's or keep's key carries its own op id), step 6's deletion; a listed path that does not
    exist only drops its file. `deleted` holds the set-aside paths deleted, and `left` each path that could not be
    deleted, with why. It takes no lock. A file it cannot read is left, named, with why. A record whose file or
    parent folder is missing is judged by io's NotFound kind, never by the OS's error number (2 on Unix, 3 on
    Windows when the parent is gone), so its why reads the same on every OS. cli's sweep runs it last,
    once it holds no lock.
  - In wave 3 it is `sweep_set_aside(git, log, fs) -> Result<SetAsideSwept, FolderError>`: it reads `<common>` from
    `git.common_dir()` and the open intents from `log`. A common_dir failure is its Err, FolderError::Git with the
    error as git gave it, with nothing read or deleted. It is never put in `left`, which names a path, so a git
    failure is never hidden. Each of its callers (cli's sweep and uninit, and folders' own) reports it as it
    reports its verb's other FolderError, after anything earlier steps did. Every other failure stays in `left`, as
    above.
  - sweep_refs tears down gone folders only, so it sets nothing aside.
- **A refused step.** A step that fails comes back as its own error (git's refusal as Git, the lock file's
  write-back as Io), with nothing moved. The step gives the op log Git and Io as they are and every other
  FolderError (MoveRefused among them) as OplogError::StepRefused with the error's text (SPEC-oplog WO-oplog-1,
  ADR 0065), here and in move_folder_with_receipts's step (WO-folders-4), so the failed record's why is the refusal itself. The
  op log hands a failed step's own error back and never answers a Failed outcome for it (SPEC-oplog WO-oplog-1),
  so an apply's Failed outcome is always a ref not where it was read, never StepRefused, and folders reads no
  StepRefused result from an apply's answer.
- **Tests.**
  - ZUT: presence as data (the root's lstat answer, the walk up, the record's volume; each case's answer and why);
    the record with and without a volume; the teardown's values; the set-aside path from a root and a name, and the
    set-aside file read back.
  - ZIT (folders zone, ADR 0069): a present, clean folder is set aside and its entry removed within the step, and
    its files are gone after the teardown with no set-aside file left; an untracked file in the folder is refused,
    naming it, with the folder, its entry and its lock file as they were; a folder whose git dir holds `modules`
    is removed in place, as before; a set-aside folder whose deletion was cut short (its file left, the folder
    partly deleted) is deleted by sweep_set_aside, and one whose op is open is left alone.
  - ZIT (folders zone): a made folder carries the lock file, and its entry survives `git worktree prune` with the
    folder moved away. A folder deleted by hand is removed as gone, its op values naming the evidence, and sweep
    tears down a gone, joined folder in one op. One whose last snapshot differs from its branch tip is refused by
    remove (NotRemovedUnsaved) and held by sweep, its branch and snapshot ref kept (ADR 0074). A folder whose
    record names another volume, and one whose parent
    refuses reading (Unix, mode 000), are unreachable: remove refuses, sweep names them, nothing changes. git
    refusing a present folder's removal leaves its lock file in place.

## WO-folders-9: a zone folder on its partners' merge; widen and narrow (ADR 0047)
- **A zone folder on its partners' merge, for one run.** A zone folder's record gains an optional last key `merge`,
  the merge its index and files stand on: `"merge":{"base":"<40-hex>","partners":["<zone>:<40-hex tip>",...]}`.
  It is written only while the folder stands there, so a record without it is byte for byte as before. The decoder
  refuses it on a request or attempt record, an empty `partners` list, a request partner's item
  (`<zone>/<request>:`), and a malformed one. A merge's partners are zones only, as `folder refresh --with` takes
  zones only (SPEC-cli 05). HEAD stays on `zone/<zone>`.
  - `set_zone_merge(git, folder, Option<&RecordedBase>) -> Result<(), FolderError>`: the caller holds
    `join-<zone>`. It writes the key, or removes it with None, and moves nothing. It is refused on a request or
    attempt folder, and for a Some with no partners or with a request partner.
  - `read_zone_merge(git_dir) -> Result<Option<RecordedBase>, FolderError>`, as read_recorded_base: None with no
    record or no key; a malformed key is an error, never None.
  - Which files move, and when, is the cli's (SPEC-cli 05 `folder refresh --with`). The key is written before the
    files move onto the merge, and removed after they move back.
- **`widen_waiting(git, log, fs, folder, paths, wait)`**: sparse_add of each path as WO-folders-1's cone rule gives it, in a request
  folder, a zone folder or a checkout (SPEC-checkouts "Upkeep in a checkout", ADR 0166), under the folder's lock (WO-folders-1, "Two locks", ADR 0109), with no `folders`, since widen
  writes no record; an attempt folder is refused.
  - Nothing is recorded: no `needed` entry and no needs.jsonl line. So `ccwuji stats` and status's gaps never count
    it, and save still refuses an edit to a widened path outside the request's paths. Need is an agent's widening
    and is counted; widen is the harness's, for one run.
  - A path not in the repository at the folder's commit (gitio path_kind) is refused, naming it, before anything
    changes. Repeat-safe.
  - Already in the cone: every path's cone-rule form is in the folder's sparse list (gitio sparse_list) or under a
    folder in it. Then nothing is run and the answer's `changed` is false.
- **`narrow_waiting(git, log, fs, folder, paths, wait)`**: sparse_set, through the cone rule, to what the folder's record asks, under
  the folder's lock, reading the record under it (ADR 0109); an attempt folder is refused.
  - For a request folder that is its work-order and needed paths. For a checkout it is its CheckoutRecord's `paths`
    (SPEC-checkouts), which a checkout's need has appended to. For a zone folder it is the `paths` the caller
    gives: the zone's paths as `ccwuji folder zone` computes them, with each partner zone's paths while the record
    has a `merge`.
  - A file holding an edit outside the narrowed cone stays where it is, as git leaves it. A save never takes the
    edit: a base entry outside the cone keeps the base's value, on disk or not (SPEC-gitio snapshot_tree_excluding,
    SPEC-snapshot "Paths outside a sparse cone"), so the save answers unchanged for it, its tip unmoved, the edit
    still on disk. A new file outside the cone is taken and refused as outside the request's paths (SPEC-cli 02,
    exit 3). Repeat-safe.
  - Already that cone: the sparse list equals the cone it would set. Then nothing is run and `changed` is false.
- **Both answer `Result<ConeSet, FolderError>`**, `ConeSet {paths: Vec<String>, changed: bool}`: `paths` is the
  folder's sparse list after the call, as gitio sparse_list reads it, and `changed` says whether the call set it. A
  whole folder has no sparse list to read: folders answers `["."]` for it itself (WO-folders-1). That value never
  comes from git, since `.` is never handed to git ("`.` is the whole tree").
  The cli reports from it (SPEC-cli 05), since the cone rule is folders' own.
- **Tests.** ZUT: the `merge` key's encode and decode, and its refusals: on each folder kind, an empty `partners`
  list, a request partner's item. ZIT (folders zone): a repeated widen or narrow answers `changed` false; widen
  then narrow brings a request folder's cone back to exactly its record's, writes no need line and leaves `needed`
  unchanged; an edited file outside the narrowed cone stays.

## Tests
ZUT: record encode/decode, gap computation, path-set choices, the floor and sweep decisions as data.
RIT (Nagatha): a zone and a request folder on a throwaway repo are ordinary worktrees (`git worktree list`,
`git status` clean); a moved folder over unsaved work is refused; clonefile shares blocks on APFS.
