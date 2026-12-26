# SPEC checkouts: a sparse checkout and its parent (standalone Wuji, contract C1, ADR 0158)

Bob's scope (creator #26310): Wuji manages sparse checkouts, ancestry, saves, conflicts, immediate-parent merges and
remote publication. It has no recursive advancement. Independent edits that share dependencies land in either order
without full copies. Wuji works without Dan and without a live Ting, and reports VCS facts only (ADR 0156). This file
is the first contract that delivers that scope. Where it and an older section disagree about a checkout, this file
holds. The older sections keep holding for the zone, request and attempt folders they name until later contracts
replace them.

## A checkout
- A **checkout** is a Wuji folder: an ordinary git worktree, sparse to the paths it was given, on a branch of its
  own. Its record names exactly one **parent**: the full name of one local branch (`refs/heads/<name>`). Wuji knows no
  other relation between branches. A checkout has no zone, no request, no work order and no level.
- The parent can be any local branch that exists when the checkout is cut: `main`, a topic branch, or another
  checkout's branch. So checkouts nest to any depth, and each one knows only its parent.
- The record is its own type, `CheckoutRecord` in wuji-types, stored where a folder record is (kind `checkout`). It
  holds `branch` (the checkout's own full ref name, `refs/heads/...`), `parent` (a full ref name as well, as join's
  `parent_ref` and `branch_ref` take them; ADR 0165), `base` (the parent commit the
  checkout's own work sits on: the cut's parent tip, then each rebase's), `paths` (the sparse paths, as given),
  `actor`, and `volume` when the record has one, written as a folder record writes it (SPEC-folders WO-folders-8).
  It holds no zone, request or partners. `need` appends to `paths`.
- **Reading it** (ADR 0163). `FoldersOps::read_checkout_record(git_dir) -> Result<Option<CheckoutRecord>,
  FolderError>` reads it; `read_folder_record` answers `Ok(None)` for a checkout's git dir, so every reader of zone,
  request and attempt records passes over a checkout as it passes over a folder Wuji did not make. Two readers must
  see checkouts too and read both:
  - folders' listing of every Wuji folder (listed_wuji_folders), so `uninit`'s removal of every folder, `disk`,
    `sweep` and the follow of a parent's checkout (below) include them. It answers each folder's record as wuji-types
    `ListedRecord { Folder(FolderRecord), Checkout(CheckoutRecord) }`, and disk's FolderDisk and SkippedFolder hold
    that type (SPEC-folders WO-folders-8, ADR 0167);
  - cli's folder context (SPEC-cli 01), which reads the checkout record before it answers that a folder is not a
    Wuji folder (ADR 0091).
- A parent branch gone when a checkout verb needs it is `FolderError::ParentMissing`, naming the parent: exit 3,
  `<parent> does not exist`, nothing changed.
- A folders function that acts only on a zone, request or attempt folder, given a checkout, is refused by its kind
  as data: `FolderError::CheckoutFolder { path }` (ADR 0167), before anything changes. Its text is `<path> is a
  Wuji checkout, which has no zone, request or attempt` (ADR 0168). cli's folder_kind_refusal reads it: exit 3,
  naming the kind, next `widen, narrow or remove it, or run its own verbs` (ADR 0169). widen_waiting, narrow_waiting, the removal functions and need_checkout_waiting
  take a checkout and never answer it.

## ccwuji folder new
`ccwuji folder new <path> --parent <branch> --branch <branch> --paths <path>... --actor <name>`
- **What it makes.** The branch `--branch` at the parent's tip, created through oplog apply (old absent), so it is
  logged and undoable. Then a worktree on it at `<path>`, `--no-checkout`, then the sparse cone of `--paths` and the
  root files (the config's `root_files` when set, else the top-level files only), then the checkout. The steps, the
  two locks (`folders`, then the folder's own) and the cone rules are make_request_folder's (SPEC-folders WO-folders-1,
  ADR 0033, ADR 0109), with the branch name and the start commit given by the caller in place of naming them from a
  zone and a request. A checkout has no build-output share in this contract (ADR 0163).
- `--paths` takes `.` for the whole tree. It needs at least one path, as a request folder does.
- **Refusals, each before anything is written (exit 3, nothing changed):**
  - `--branch` names a branch that exists: `<branch> already exists; Wuji makes a checkout only on a new branch`. Wuji
    never takes over a branch it did not make.
  - `--parent` names no local branch: `<branch> does not exist`.
  - `--parent` equals `--branch`.
  - `<path>` exists and is not an empty folder.
- A `--branch` or `--parent` that is not a valid branch name is a usage error, before folders runs: exit 2, outcome
  `usage`, `<name> is not a valid branch name` (gitio check_ref_format on `refs/heads/<name>`; ADR 0169).
- **Answer:** exit 0, outcome `made`, lines `made checkout <path> on <branch>, from <parent> at <commit>` and the
  sparse paths; next `make your change, then ccwuji save`. JSON `path`, `branch`, `parent`, `base`, `paths`.
- The existing `folder request`, `folder zone` and `folder attempts` stay until a later contract replaces them. A
  checkout is not one of them, and their verbs refuse a checkout by its kind.
- **Upkeep in a checkout** (ADR 0166): `folder remove`, `folder widen` and `folder narrow` take a checkout as they
  take a request folder. narrow sets the cone back to the record's `paths`. `folder keep`, `folder drop`,
  `folder refresh`, `folder restart` and `folder release` refuse a checkout by its kind (FolderError::CheckoutFolder;
  exit 3, naming the kind), since each acts on zones, attempts or partners. `folder remove --drop` is remove's, and
  takes a checkout.
  - **What remove keeps for a checkout** (ADR 0173). Wherever removing a request folder keeps a ref under
    `refs/wuji/dropped/<zone>/<request>/<op id>/` (a branch joined only by content, `--drop`, `--force`), removing a
    checkout keeps the same ref under `refs/wuji/kept/<branch name>/<op id>/` instead: the branch tip at `branch`,
    and the snapshot (`refs/wuji/checkout-snap/<branch name>`'s commit, SPEC-snapshot) at `snapshot`. `<branch
    name>` is the checkout's branch without `refs/heads/`. A checkout has no zone or request, so it cannot use the
    dropped namespace, and the verbs that write that namespace leave with request and zone folders (ADR 0168). This
    is the namespace a checkout's save-push keeps its remote copies under (ADR 0162), here kept locally, with the
    op id as one more name part. The answer and the JSON name the ref, as a request folder's do (SPEC-cli 05).
  - **Joined, for a checkout,** is judged against its parent and nothing else (ADR 0175). The branch tip contained in
    the parent's tip removes it keeping nothing. Its changes found on the parent by content (SPEC-cli 05's patch-id
    and tree tests, from the record's `base`) keep the tip as above, with Kept's `on` as `ContentOn::Parent`, a
    wuji-types arm only a checkout's removal answers. The line is `removed <path>: its changes are on <parent>; its
    branch tip is kept at <ref>`, with `<parent>` short, and JSON `kept` is {ref, on: `parent`}. Neither:
    `FolderError::NotOnParent { path, branch, parent }`, `branch` and `parent` the record's full ref names, a
    wuji-types arm only a checkout's removal answers, with nothing changed. cli words it `branch <branch> of <path>
    is not contained in <parent>, and its changes are not on it`, both names short, with the exit and outcome it
    gives a request folder's NotJoined (SPEC-cli 05) and its own next, `repeat once the checkout has joined its
    parent`, wherever cli answers it (removal, upkeep, sweep). NotJoined's next names a request and its zone, so a
    checkout never borrows it. No zone appears in a checkout's construction or answer:
    ContentOn's `Zone` and `Origin` arms and NotJoined, whose `zone_branch` names a zone branch, are a request
    folder's, and leave with request folders (SPEC-separation, ADR 0175).
  - **uninit** reads a checkout as it reads a request folder (SPEC-cli 09 check 1). A present checkout with unsaved
    work is named. A gone one is named when its snapshot `refs/wuji/checkout-snap/<branch name>` holds a tree its
    own branch's tip lacks and is not held elsewhere (SPEC-folders uninit_folder_checks). The checkout's branch is
    outside Wuji's names, so uninit leaves it. The snapshot ref is what it would delete.
  - **Remove's locks.** cli holds `join-<parent>` and the checkout's own branch lock (below, "Locks"), then
    `folders`. folders' teardown takes the folder's own lock under `folders`, as for a request folder
    (SPEC-folders WO-folders-1 "The order"), so cli takes no folder lock of its own.
  - A kept ref is kept as a dropped one is: sweep never takes one unasked, `disk` reports it in its namespace, it
    goes only by name with `ccwuji sweep --ref`, and `uninit` names it before deleting it with every ref under
    `refs/wuji/` (SPEC-folders "Dropped refs are kept", SPEC-cli 09). A caller that wants a copy that outlives
    `uninit` copies it outside `refs/wuji/` (ADR 0168).

## The agent verbs in a checkout
status, save, snapshot, save-push, absorb, need, join, resolve and undo run in a checkout as they run in a request
folder (SPEC-cli 02, 03, 04), with these differences:
- **The actor** is the checkout's branch name without `refs/heads/`, from the record.
- **Locks** (ADR 0174). A branch moves only under its own join lock, `join-<branch_lock_key>` (SPEC-oplog). A
  checkout's branch is moved by its own verbs and also by a child checkout's join, which holds this branch's lock as
  its `join-<parent>`. So a verb that moves or deletes the checkout's own branch (save, save-push's save, absorb,
  undo, resolve, join, `folder remove`) holds the checkout's own branch lock as well as `join-<parent>`.
  - A run that holds two join locks takes them in the byte order of their keys, and takes one lock once when the two
    keys are equal. Keys can collide, so ancestry gives no safe order, but a fixed order of keys does: no two runs
    wait for each other.
  - Both come before `folders` and any folder's lock, as `join-<zone>` does (SPEC-folders WO-folders-1 "The order").
- **save** commits every change in the checkout's cone, under the save rules the config gives (cap, refused patterns,
  formatter), or their defaults with no config. A checkout has no paths of its own to keep edits inside: what a change
  may touch is the caller's.
  - **No Wuji trailer** (ADR 0170). The message Wuji gives git is the sentence as the subject, with no
    `Wuji-Change-Id`, `Wuji-Request` or `Wuji-Zone`. The repository's commit-msg hook may still change it, as for
    every save (SPEC-snapshot). Those name a request and a zone, which a checkout has not. The
    checkout's branch and its commits are its identity. A caller that keys its own records does so by its own ID,
    in its own records. join's replay keeps whatever a commit's message holds, as it does for every commit.
- **need** adds paths to the cone and appends them to the record's `paths`; `.` is allowed and makes the cone the
  whole tree. It records no gap and judges no path against any other list. It is FoldersOps'
  `need_checkout_waiting(folder, paths, wait) -> Result<CheckoutRecord, FolderError>` (ADR 0167), answering the
  record; `Needed` and need_waiting stay a request folder's.
- **absorb** folds the checkout's unsaved fixes into its own commits, as in a request folder (SPEC-cli 02, SPEC-join
  WO-join-10), with the parent in the zone's place. It is JoinOps' `absorb_checkout(parent_ref, branch_ref, base,
  tree, paths, actor)`, with `base` the record's base.
  - **Its own commits** are first_parent_list(base, the branch tip). Those the parent's tip holds are not
    rewritten, since a join already gave them to the parent; the rest may take a fold. A hunk whose commit the
    parent holds is left, why `the commit that last touched these lines is already in <parent>`, the parent short.
  - **No attempts:** a checkout has none, so absorb asks no attempts_left and has no AttemptsRemain refusal.
  - **The op** is absorb's, keyed `absorb:<branch ref>:<T>:<new tip>`, under the two locks above.
  - **Refusals:** the parent missing is ParentMissing's answer (`<parent> does not exist`, exit 3); the branch
    missing is `the branch <branch> does not exist, so absorb rewrites nothing; nothing moved`, exit 3. Each names
    no zone or request, with branch names short. absorb's other answers and lines are a request folder's
    (SPEC-cli 02), `commit <id> of this request` reading `commit <id> of this checkout`.
  - **Its next when nothing is left.** A request folder's Absorbed with nothing left takes the next status would
    give, and a checkout's status gives none (below). So a checkout's Absorbed with nothing left, and its
    `nothing-to-absorb` (nothing changed, the same state; Coord-cli #28549), give `make your change, then
    ccwuji save`, the next a new checkout gives (above), word for word (cli #28792): its work goes on with save, and when to join is
    the caller's (Coord-cli #28533). With anything left it is `ccwuji save "<sentence>"`, as in a request folder.
- **status** reports ancestry as facts: the branch, the parent, the base, the parent's tip, how many commits of the
  checkout's own sit above the base, and whether the parent has moved since the base. It gives no advice: one line
  per fact and no next. JSON `branch`, `parent`, `base`, `parent_tip`, `commits_above_base`, `parent_moved` (ADR
  0169).
- `--with` (partners) is refused in a checkout: exit 2, usage, `a checkout has no partners; --with is not a checkout
  verb`.
- **disk and sweep** list a checkout with the line `<path> is a checkout of <parent> on <branch>` (ADR 0169).
- **Branch names in lines** are short, without `refs/heads/`, in every checkout line: disk's and sweep's, `folder
  new`'s made line, ParentMissing's `<parent> does not exist`, NotOnParent's line, the actor. The record keeps the full ref names.
- **Usage names one verb** (ADR 0172). The answer of `folder new`, of an upkeep verb and of every agent verb run in
  a checkout prints that verb's own usage forms and no other verb's, a usage refusal included. It never prints the
  `folder` group's other subcommands or the full verb list. Only `ccwuji help` lists every verb. Until removal it
  keeps the zone and landing verbs, in the group marked as leaving (SPEC-cli 08, ADR 0166).

## join in a checkout
The caller holds lock `join-<key>`, `<key>` being `branch_lock_key` of the parent's branch name without
`refs/heads/` (SPEC-oplog "A branch's join lock", ADR 0174), so every valid parent names its lock and `folder new`
accepts no parent its verbs then refuse. It has run oplog recover. join reads the parent's tip. This lock is
`join-<parent>` everywhere in this file.
- **The checkout's own unsaved work** is saved first, never a refusal, as SPEC-cli 03 item 1 says for a request
  folder. The subject is `<branch name>: work saved at join`, the branch short, as the actor is, with no Wuji
  trailer ("save" above). Its snapshot is taken on every join, and whatever it moved is named in every answer,
  refusals included, as that item says.
- **The entry point** (ADR 0165) is join's `join_checkout_settling(git, log, fs, folder, parent_ref, branch_ref,
  base, actor, receipts) -> Result<Settled<BaseJoinAnswer>, JoinRunError>`, JoinOps' `join_checkout` (SPEC-api). It
  takes no zone, partners or origin. join writes no record. The caller writes the record's new base from the
  answer with FoldersOps' `rewrite_checkout_base`.
- **The base is in the op** (ADR 0165, SPEC-join WO-join-7). The rebase op and resolve's final op for a checkout
  record `base_before` and `base_after` in their values, each `{"base":<hex>,"partners":[]}`, as a request's do. So
  `recorded_base` reads them, and undo of a checkout's rebase or resolve puts the record's base back with the
  branch, and a kill between the op and the record's rewrite is finished from them, both as for a request (SPEC-cli
  03 item 3, 04). A fast-forward of the parent records none and leaves the base as it is.
- **Parent at the base:** one op moves the parent from the base to the checkout's tip, a fast-forward only. The
  answer is Joined: `joined: <parent> moved forward from <old> to <new>`, next `nothing to do: the checkout is on its
  parent`.
- **Parent moved:** the checkout's own commits are replayed onto the parent's tip by WO-join-2's rule (the range from
  the later of the record's base and merge_base(parent tip, checkout tip); no commit the parent already holds; no
  origin clip, since a checkout has none). A record's base that is not an ancestor of the checkout's tip (a branch
  moved by hand) falls back to merge_base alone, as SPEC-join's replay range says (ADR 0060). Clean: one op moves the checkout's branch, the folder moves with it
  (move_folder_with_receipts), the record's base becomes the parent tip, and join stops: Rebased, `rebased: <branch>
  moved from <old> to <new>, replayed onto <parent> at <parent tip>`, next `ccwuji join`. The parent is not moved.
- **Conflict:** nothing moves; the conflict state is written; the files are listed; next `ccwuji resolve`, as WO-join-3.
- **Repeat:** a checkout whose tip the parent already holds answers Joined and moves nothing.
- **NothingToJoin** (ADR 0151) holds as for a request.
- **A tip behind its base.** No Wuji verb leaves a checkout's tip below its record's base, but a branch moved by
  hand can be. Such a checkout has no commits since its base, so NothingToJoin does not apply, and its replay range
  falls back to merge_base (above). When the parent is an ancestor of the tip, the parent fast-forwards to the tip,
  as a parent at the base does. It gains only commits the base's history already holds. Nothing moves backward,
  nothing is lost, and `ccwuji undo` puts the parent back. A parent that already holds the tip is the repeat above.
- **Immediate parent only.** A join moves the parent or the checkout's own branch, and nothing else: never a branch
  above the parent, never a sibling. No verb moves a checkout onto its parent's new tip by itself: that is the
  checkout's own next join.

## Who else sees the parent move
One rule covers every folder that has the parent checked out (ADR 0161): a join never leaves a folder's files behind
its branch, and never writes into a folder that is not Wuji's. A folder that would be left behind is a refusal before
anything moves, never a move followed by a warning.
- **A Wuji checkout on the parent branch** (the parent is itself a checkout's branch) follows the move when nothing
  in it is unsaved. Before any move, join takes that folder's own lock (after `join-<parent>`) and reads its status.
  - **Unsaved changes in its cone:** refused before anything moves, outcome `checked-out`, the line `<parent> is
    checked out in checkout <path>, which has unsaved changes, so moving it would leave them behind the branch`, next
    `cd <path> && ccwuji save, then repeat the same command` (the next reaches that folder by cd, ADR 0085). Nothing
    moves.
  - **Clean:** the parent moves, then the folder moves from the old tip to the new one under the lock it still holds,
    by the zone folder's move (SPEC-cli 06 "Zone folders follow their branch", ADR 0057).
  - **That folder's move still fails** (an edit written between the status read and the move, or a git failure):
    the ref move stands, since moving it back is a backward move, and join adds the line `checkout <path> not moved:
    <why>`. The folder is then behind its branch, and its own agent verbs finish the move first, as a keep's
    unfinished move is finished (ADR 0073), by the integration folder's rule (SPEC-cli 06: the folder's index tree
    equals the tree of the old value of the last op that moved its branch). Until it is finished, save in that
    folder refuses, exit 3, outcome `left-behind`, naming the files in the way, so no commit there can undo the move
    (ADR 0169).
- **Any other worktree attached to the parent** (a worktree that is not a Wuji folder, such as the repository's
  main folder with `main` checked out): join refuses before anything moves, as ADR 0157 refuses publish: outcome
  `checked-out`, one line per path, `<parent> is checked out at <path>, so moving it would leave that checkout's
  files behind the branch`, owner `whoever works in <path>`, as publish's checked-out answer gives it (ADR 0169), next
  `git -C <path> switch --detach, then repeat the same command`. The check is SPEC-land
  04's attached_checkouts, here for the parent.
  This keeps creator's disposition for attached checkouts (refuse, no automatic sync of a folder Wuji does not own).
  The repository's main folder is the common case: with the parent checked out there, every join into that parent
  is refused until the folder is detached or moved to another branch. Wuji does not detach it.
- **The guard.** When the guard is installed and holds the parent (the origin, integration or a protected branch),
  join's move goes through the guard as every Wuji op does. The guard holds VCS protections only (SPEC-land 06, ADR
  0160): join's op lists the parent's move, so it passes, and no evidence rule is asked of it. Evidence stays a check
  of land, publish and publish-hotfix alone.

## Publishing a branch (contract C3, ADR 0162)
A branch reaches a remote by one leased push and a read-back, land's push_branch (SPEC-land 08). Publication carries
no evidence, judges no rule and knows no batch: what is ready to publish is the caller's call.
- **A checkout's own branch:** `ccwuji save-push` in the checkout (SPEC-cli 02). Its branch is rewritten by each
  rebase, so the remote's earlier copy is kept at `refs/wuji/kept/<branch name>/<old id>` on the remote when it is the
  branch's last verified push.
- **Any local branch, fast-forward only:** `ccwuji push <branch> [--remote <name>] --actor <name>`, run anywhere in
  the repository, a checkout or none, with or without a config: `--remote` is all it needs from one. Its usual use
  is a parent after joins have moved it.
  - **The remote** is `--remote`, else the config's `remote`. Neither: exit 2, outcome `bad-config`, `no remote is
    named, so push has nowhere to push; nothing ran`, next `ccwuji push <branch> --remote <name>, or ccwuji init
    --remote <name> --replace`.
  - **The tip.** Under lock `join-<branch>` (the branch's `branch_lock_key`, SPEC-oplog, ADR 0174), after recover, the branch's tip is read;
    the lock is released before the push, as save-push's is. `<branch>` not a local branch: exit 3, `<branch> does
    not exist`, nothing ran, next `name a local branch: ccwuji push <branch>`. Here `<branch>` is printed as written,
    a placeholder as in the config refusals' nexts ("Configuration"): the name given is the one that does not exist,
    so repeating it would only be refused again.
  - **The push** is push_branch with {kind `push`, `refs/heads/<branch>`, the tip, kept None}. The branch keeps its
    name on the remote.
  - **Answers.** `ref` below is `refs/heads/<branch>`.
    - Pushed: exit 0, outcome `pushed`, `pushed <ref> to <remote>; <remote> holds <id>`, next `nothing to do`.
    - AlreadyThere: exit 0, outcome `already-pushed`, `<ref> on <remote> is already at <id>`, next `nothing to do`.
    - RemoteAhead: exit 0, outcome `remote-ahead`, `<remote> holds <ref> at <remote id>, which already contains
      <id>; nothing was pushed`, next `nothing to do`. Wuji takes nothing in from the remote.
    - Diverged: exit 3, outcome `remote-diverged`, `<remote> holds <ref> at <remote id>, which <branch> does not
      contain; nothing was pushed, and the remote keeps its commits`, owner `whoever else pushed <ref> to <remote>`,
      next `decide which line stands; Wuji pushes a branch only forward`. With no remote id (deleted while this ran):
      `<ref> was deleted from <remote> while this ran; nothing was pushed`, next `ccwuji push <branch>`.
    - NotVerified, RemoteRefused, LocalHookRefused, Unreachable and Failed: save-push's lines, outcomes, exits and
      owners (SPEC-cli 02) without the `the commit is saved here; ` opening, each next `ccwuji push <branch>` after
      its own fix.
  - **JSON.** {verb: `push`, ok, outcome, next, branch, commit (the tip pushed), remote, ref, remote_commit (what
    the remote holds at the end, null when not read), reason (as save-push's)}.
  - **What it never does.** It never moves a local ref but git's own record of a push that landed (the branch's
    remote-tracking ref, moved to the tip pushed, as plain `git push` moves it; SPEC-land 08, ADR 0177), never
    pushes a branch backward, never pushes without a lease, and pushes no ref but the branch. A remote that guards the branch itself (a guarded origin on this machine
    included) judges the push with its own hooks; its refusal is RemoteRefused.
  - undo passes over a push's record, as over save-push's (marked with the remote, SPEC-oplog WO-oplog-2); the
    remote is not moved back.

## Configuration
- A checkout needs no zone and no landing configuration. `ccwuji init --actor <name>` alone writes a config: `--origin`,
  `--integration` and `--remote` become optional. A verb that needs one of them (the landing verbs, save-push's
  remote) refuses with exit 2, bad-config, naming the key. Its next names the real flag: `ccwuji init --origin
  <branch> --replace`, `ccwuji init --integration <branch> --replace` or `ccwuji init --remote <name> --replace`
  (ADR 0171).
- In the config each of the three is optional, and one accessor for each answers that bad-config when it is absent
  (WO-cli-config-optional).
- A re-init that leaves out `--origin`, `--integration` or `--remote` keeps the value the config already holds, as
  init as built keeps the other keys it is not given. Only a value given that differs from the one held needs
  `--replace` (SPEC-cli 01).
- Making a folder takes the config's `floor_bytes` when it is set, else DEFAULT_FLOOR_BYTES, with or without a
  config.
- `guard status --json` shows an absent `origin`, `integration` or `remote` as `null`.
- The checkout verbs also run with no config at all, on the defaults (SPEC-cli 01 "Config"). They never write one.
  The checkout verbs are `folder new`; `folder remove`, `folder widen` and `folder narrow` given a checkout
  ("Upkeep in a checkout"; SPEC-separation "What stays"); every agent verb run in a checkout ("The agent verbs in a
  checkout"); and `ccwuji push` when `--remote` names the remote. With no config and no `--remote`, push answers
  its `no remote is named` refusal below, never a missing-config refusal.

## Safety in an existing repository
- Wuji writes only: the branches it makes, the parent a join moves, its folders, its records and refs under
  `refs/wuji/` and `<git-common-dir>/wuji/`, the worktree entries of its folders, and the remote-tracking ref git
  moves to the id a push or save-push landed (SPEC-land 08, ADR 0177). It never rewrites, deletes or
  moves a branch it did not make, except a parent moved forward by a join.
- Nothing is moved backward and nothing is forced. Every move is an op with its old value checked, so a branch moved
  by someone else meanwhile is refused (exit 4), never overwritten.
- A worktree that is not a Wuji folder is never written to. A move that would leave any folder's files behind its
  branch, Wuji's or not, is refused before it is made (above).
- On a remote Wuji writes only the branch a push or save-push names, leased, and a save-push's kept ref, created
  where it was absent. It never deletes or moves back a remote ref.

## No outside program
No checkout verb starts or reads Dan, Ting, Jin or any program but git, with one exception: save runs the formatter
the repository's own config names (the save rules above), as save does in every folder. With no formatter configured,
save starts none. A team setting such as `CODETEAM_SESSION` changes no answer of a checkout verb.

## Orders
| Order | What | Needs first |
|---|---|---|
| WO-gitio-checkout-types | in wuji-types and wuji-api: CheckoutRecord, ListedRecord, FolderError::ParentMissing and CheckoutFolder, FoldersOps' make_checkout_folder, read_checkout_record and need_checkout_waiting; FolderDisk and SkippedFolder hold ListedRecord; SnapshotTarget as an enum with its Checkout variant and snapshot_ref_name's checkout ref (SPEC-snapshot, ADR 0171) | nothing |
| WO-snapshot-checkout | snapshot and save for a Checkout target: the ref `refs/wuji/checkout-snap/<branch name>`, no trailers (SPEC-snapshot, ADR 0170, ADR 0171) | WO-gitio-checkout-types |
| WO-folders-checkout | the `checkout` record kind, make_checkout_folder (branch and start given), read_checkout_record, read_folder_record's None for a checkout, listed_wuji_folders including checkouts | WO-gitio-checkout-types |
| WO-join-checkout | join and resolve on a parent ref in place of a zone name; no partners, no origin clip | nothing |
| WO-cli-checkout | `folder new`, the agent verbs in a checkout, the attached-parent refusal | the two above |
| WO-cli-config-optional | the config's `origin`, `integration` and `remote` optional (an Option each), with one accessor each that refuses bad-config naming the key; `init --actor` alone; the checkout verbs on no config | nothing |
| WO-land-push-branch | push_checkpoint becomes push_branch (SPEC-land 08, ADR 0162), with its LandOps row; save-push's request answers unchanged | nothing |
| WO-cli-push | `ccwuji push`, and save-push in a checkout | WO-land-push-branch, WO-cli-checkout |
| ACCEPT-6 | the standalone drive (ACCEPT 06) | WO-cli-checkout, WO-cli-config-optional, WO-cli-push |

## Tests
- ZUT: the record's encode and decode for a checkout; the refusals of `folder new` as data; the join decision (parent
  at base, moved, conflict, repeat) from the tips as data.
- ZIT: folders, a checkout made on a throwaway repository is sparse to its paths and on its branch; join, the four
  join cases on a throwaway repository, with a grandparent branch left unmoved in each; a parent checked out in a
  Wuji checkout with an unsaved change is refused with nothing moved, and after a save there the join moves the
  parent and that folder follows; save in a folder left behind its branch refuses until the move is finished.
- push (cli, ZIT, a throwaway bare remote): each answer of "Publishing a branch" with its exit and JSON; no remote
  named is bad-config with nothing run; a branch moved by a join and then pushed is on the remote at its tip, read
  back.
- End to end: ACCEPT 06.
