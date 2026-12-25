# WO-land-15: release lines, opened from a tracked policy (ADR 0131)

A release line is a set of branches for one `X.Y` version, one per role the policy names: by Bob's branch standard,
`develop-X.Y.x` and `candidate-X.Y.x`. land opens a line, or adopts one already partly made, and lists the lines
it finds. It creates and publishes refs only: it never moves, renames or deletes an existing branch, never touches
`main`, and never edits the guard's lists, sets an upstream or records a parent. The verbs are cli's: `ccwuji
add-release` and `ccwuji releases` (SPEC-cli 10).

- **Who owns what.** Wuji owns a line's intent: which line, its version and numbering, the policy, its branch names,
  the start revisions, publication, the dry run, discovery, the plan it prints and every refusal. ccvcslib, under
  gitio, owns the ref mechanics, and adds no question for this (its ADR 0101). Dan reads lines by name and creates
  none.
- **Where it lives.** A pure plan function, which decides from what was read, and the steps that read and write
  through the git traits and LogOps (00 "Wave 4"). Names as built. The plan function is tested with no git (house
  rule 5); the steps over git-memory and LogMemory.
- **No lock, one op.** Unlike every other land order, the caller holds no lock `land` and no folder lock: every
  write checks first (below). A run, a dry run included, is one op in the op log, for history and for its scratch
  refs, with the actor the caller gives. It changes no folder's files and offers no undo.
- **The git calls.** GitRefs read_ref, list_refs, check_ref_format, rev_parse and update_refs_labelled; GitHistory
  is_ancestor; GitRemote ls_remote, fetch_ref, push_labelled with `atomic: true`, and remote_push_urls; GitObjects
  tree_entry and object_bytes. No gitio method is added. push_labelled with `atomic: false` is never used.

## The policy: `.wuji/release.toml`
The policy is a tracked file, committed and shared by every clone. It holds no credentials, URLs or machine
values: remotes are named as git names them, and their URLs stay in each clone's git config.

```toml
version = 1

[version_source]
kind = "tags"
tag = "v{major}.{minor}.{patch}"

[line]
base = "develop"

[[line.branch]]
role = "develop"
name = "develop-{major}.{minor}.x"

[[line.branch]]
role = "candidate"
name = "candidate-{major}.{minor}.x"

[publish]
remotes = ["origin"]
```

- `version_source.kind = "file"` takes `path` and `key` in place of `tag` (for example `Cargo.toml` and
  `package.version`). `line.base` is a branch name. `publish.remotes` is a non-empty list.
- **Read at a commit, never from the working tree.** GitObjects tree_entry and object_bytes read
  `.wuji/release.toml` at the policy commit, so an uncommitted edit has no effect until it is committed. land decodes
  it with the workspace's TOML parser (`toml_edit`, as gitio and cli use it).
- **The policy commit.** The commit given as `--policy-at`, else the local tip of the Wuji config's origin branch
  (`LandRefs::origin_branch`), the branch this store lands onto. `base` is named inside the policy, so the policy is
  never looked for at `base`. Its full id is printed in the plan.
- **No origin branch.** With no `--policy-at`, and in `releases`, an origin branch that does not exist is a refusal
  naming its full ref name, as after-publish's RefMissing names it (05), before anything else is read. It is a typed
  answer, never a git error made from land's own text.
- **No policy file** at the policy commit: `NoPolicy {branch, commit}`, refused before anything else is read.
- **Checked when read, before any branch is read.** A failure is `BadPolicy {key, rule}`, naming the key and the
  rule it breaks:
  - each name template holds `{major}` and `{minor}`;
  - each gives a valid ref name (check_ref_format on `refs/heads/<name>`);
  - no two give the same name;
  - none can give `main`, `base`, or the origin or integration branch of `LandRefs`;
  - the roles are distinct;
  - each remote is one this clone has: remote_push_urls answers at least one URL;
  - `version` is 1, and the keys are those above, with no others.
- **The line record** is the first remote of `publish.remotes`. The local refs and the other remotes are copies. The
  remote order is the policy's alone: no per-clone value adds to it or reorders it.
- **Samples.** cli ships two, `develop-candidate` (above) and `develop-only` (one role, `develop`). land holds
  their text, so cli prints it.

## Numbering
The version source gives the current version V = X.Y.Z, read through the policy commit's policy at `base`'s resolved
id (rev_parse). With `kind = "tags"`, it is the newest tag matching the template that `base` reaches: list_refs
under `refs/tags/`, sorted by version newest first, and the first that is_ancestor of `base` (or equal to it). With
`kind = "file"`, the value at `key` in the file at `path` at `base`'s id, which must read `{major}.{minor}.{patch}`.

- `Feature` on 3.2.4 opens 3.3.x: a feature moves the second number. It never makes 3.2.x as a side effect.
- `Major` on 3.2.4 opens 4.0.x.
- `Version(3.2)` names 3.2.x and needs no V.
- **No V.** `Feature` and `Major` with no V are refused `NoVersion {looked_for, base, base_id}`: no tag matching the
  template reachable from `base`, or no file or key at `base`'s id, or a value not of that form. To decide it, the
  run reads only the policy, `base` (rev_parse) and the tags or the file. It reads none of the line's branches in
  any store (no read_ref, no ls_remote, no fetch), and writes nothing. Its next is `--version <X.Y> --from <rev>`.
- **No base branch.** `Feature` and `Major` read `base`; a `base` branch that does not exist is a refusal naming its
  full ref name, as "No origin branch" is, before any of the line's branches is read. It is never `UnknownRevision`,
  which is for a word the caller gave. `Version(X.Y)` does not read `base`, so it is never refused for it.
- **Start ids.** `P` is a branch's planned id. `--from <rev>` sets every role; `--from <role>=<rev>` sets one role,
  once per role, and a role not named takes the bare `--from`, else the default. A role the policy does not name is
  `UnknownRole`. Each revision is resolved with rev_parse to a full commit id; one that resolves to nothing is
  `UnknownRevision {rev}`. Defaults with no `--from`:
  - `Version(X.Y)`: every role starts at the newest `vX.Y.*` tag (by the tag template). With no such tag and no
    branch of the line in any store: `NoTagForVersion {version}`, nothing written.
  - `Feature` and `Major`: every role starts at `base`'s resolved id.
- **A run with no `--from` at all** reads the line's branches in every store (below) before it settles a start id,
  then asks first: is there an unfinished plan for this version in the op log ("The plan in the op log")?
  - **With an unfinished plan,** every role keeps that plan's start id, even when the line record holds every branch.
    The stores are judged against the plan's ids, and the first rule that applies is the answer:
    1. Each branch the line record holds must contain its role's plan id; one that does not is `PinConflict`.
    2. Where the line record does not hold a branch, a copy diverged from the plan's id, or unrelated to it, is
       `CopyConflict`. A copy behind it (a strict ancestor) is stale, not a conflict. A copy at or ahead of it is
       present.
    3. No branch absent from any store: `AlreadyOpen`. It records the plan as finished and writes no ref.
    4. Otherwise `LinePartlyOpen`, nothing written, with the pinned form as next: the plan's ids and the policy
       commit this run goes on under ("The answer", the pinned form's policy commit).
  - **With no plan logged:**
    - the line record holds every branch: each copy is judged against the line record's id; an absent copy is made
      there (`Opened`), and with nothing to make the answer is `AlreadyOpen`;
    - some store holds at least one of the line's branches, and the line record does not hold them all:
      `LinePartlyOpen`, nothing written. In its pinned next each role takes the line record's id, else the local
      copy's, else this run's start id as a new pin;
    - no store holds any of the line's branches: the line is new, and it starts at the start ids. The first-ever
      line is never `LinePartlyOpen`.
  - The next says where each role's id came from, in these words:
    - `<role> keeps <id> from the unfinished plan of <time>`;
    - `<role> takes <id> from the line record: no plan for this line is logged in this clone`;
    - `<role> adopts <id> from the local copy: no plan for this line is logged in this clone`;
    - `<role> starts at <id>, new in this run: no earlier id was found`.

    A role given by `--from` says `<role> takes <id> from --from`, also when that id differs from an unfinished
    plan's or the line record's, which the run then judges as the pin. A `Feature` or `Major` role, which starts at
    `base`'s resolved id with no earlier id found, says `<role> takes <id> from <base>`, `<base>` the branch as
    given. `new in this run` is only for an id this run computed from the version source, with no earlier id found.

    These wordings are the promise; the type land keeps for where an id came from is its own. The cli prints a
    pinned next only through land's pinned_next_lines, and never matches on that type (Coord-land #23086).
  - So `Feature` asked twice before the version source moves answers `AlreadyOpen`. It does not open the next line.

## Reading, judging and writing
- **Read every branch first, in every store.** Locally, read_ref of each planned branch. On each remote, one
  ls_remote of `refs/heads/*`. A write's stale refusal names only the first ref it found changed, so no sibling's
  state is ever inferred from it. The line record that cannot be read stops the run before any write:
  `RemoteUnreachable` (GitError::is_unreachable, SPEC-gitio "Reading a remote's failure").
- **The pin.** When the line record holds a branch at `R`, `P` must be `R` or an ancestor of `R` (is_ancestor). If
  not, the line exists and does not hold what was pinned: `PinConflict {branch, pinned, found}`. Found by the first
  read, it refuses the whole line before anything is written. Found in a later round or at a later remote, it stops
  every write still to come, and writes already made in other stores stand: none is undone, and the answer lists
  them.
- **Each copy**, judged against the reference id: `R` when the line record holds the branch, `P` otherwise. The line
  record itself counts as a copy when it does not hold the branch. A copy is one of:
  - **absent:** created at the reference id;
  - **at or ahead of it:** present, nothing written;
  - **behind it** (a strict ancestor): present and stale, reported, nothing written. Bringing it up to date is
    ordinary work. With no line record holding the branch, a copy behind `P` does not stop the line: the branch is
    made on the line record at `P`;
  - **diverged or unrelated:** divergent, reported with the store, the branch and both ids, nothing written to it.
    With the line record holding the branch, the line goes on. Without, the copy contradicts `P`:
    `CopyConflict {store, branch, planned, found}`, and the whole line is refused.
- **Objects.** is_ancestor needs both commits here. A commit this store lacks is fetched first (fetch_ref) into a
  scratch ref. An equal id needs no ancestry check and no objects. A branch is made, or pushed to another remote,
  only at a commit this store holds, so a line record's `R` that is not here is fetched before the write, even when
  no comparison needed it. A scratch fetch writes only the run's own scratch ref.
  - **How land knows a commit is missing.** Before it compares or writes at an id read from a remote, land reads that
    commit here (GitObjects commit_info). When the read fails, land fetches the remote's ref that holds the id into
    the scratch ref, once, and reads again. It never judges the failure by git's text. A failed fetch is
    `RemoteUnreachable` when GitError::is_unreachable says so, and otherwise the git error as it is. A read that
    still fails after the fetch is the git error as it is.
- **Write only the absent branches; guard the present ones.**
  - **Locally,** one op through LogOps apply, label as every op carries (update_refs_labelled under it): a create
    (old absent) for each absent branch, and a guard `x -> x` at the id just read for each branch of the line that
    is present. A guard moves nothing; it makes the whole write fail if that sibling changed after the read, and git
    checks it under the ref's lock.
  - **On each remote,** in the policy's order: a remote intent opened as publish opens one (04), through LogOps
    open_remote_intent and closed with close_intent, both wave 4's methods (SPEC-api), then one push_labelled with `atomic: true`, a create (lease absent) for each branch absent there and a push of the same id
    leased at it for each present one. git checks an unsent guarded ref's lease against the refs the remote
    advertised when the push began, not under the remote's lock. So a sibling deleted after that advertisement is
    not caught, and the new branch can land with it gone. The next run's read finds it absent and makes it again.
  - No write forces, deletes or moves an existing branch. The only old value a line's write carries is a guard's,
    and no write to a line's branch deletes it.
- **Rounds.** A stale refusal (locally, or a stale outcome on a remote) means another run changed one of the line's
  branches after the read; nothing moved there, since each write is all or none. land reads every branch again and
  judges again. Each round writes, finds every branch present, or refuses a conflict. After three rounds that each met
  a change: `KeptChanging {branches}`, naming what kept changing. A retry is safe, not promised to converge.
- **Two runs at once.** The local write is a compare-and-set: one run makes the branches, and the other's next round
  finds them present or conflicting. On a remote, the remote checks each created branch under its lock, with the
  advertisement limit on guarded siblings above.
- **Scratch refs** are `refs/wuji/release-scratch/<op id>/<remote>/<branch>`, the op id being this run's. A run
  deletes its own when it ends, each delete leased at the id it fetched, and never deletes another run's. Nothing in
  the op log tells a live run from a killed one: each record a run writes is one apply, so a live run has no open
  intent between them, and a remote intent is open only around a push and stays open after a kill (SPEC-oplog
  "Remote intents"). So a killed run's scratch refs stay until `ccwuji uninit` removes them with Wuji's other refs
  (SPEC-cli 09). A scratch ref left behind only keeps objects; deleting a live run's would break its write.
- **Dry run** writes nothing to the repository: no ref, no object, no fetch. Its one write is its op-log record
  ("The plan in the op log"). It reads every branch and judges what it can without objects:
  absent, equal to the reference id, or with ancestry known where both commits are already here. A branch whose id
  this store lacks is `Unknown`: "present at `<id>`; whether it holds `P` is unknown until `<remote>` is fetched".
  A dry run never reports such a branch as done or as a conflict.

## A push that fails
- **A rejection** is the remote's answer, one outcome per ref: a ref already at the pushed id is up to date, one at
  another id is stale (the next round), and the rest are refused with the atomic refusal, Refused(Other(`atomic push
  failed`)), as SPEC-gitio's push_labelled row gives it. A ref refused for another reason (a hook, say) is
  `PushRefused {remote, refname, reason}`. The reason is the refusal as gitio types it: Other's text as git wrote
  it, and for Hook and NonFastForward, which carry no text, land's words for the kind.
  - **Only the atomic refusal**, on every ref refused and no ref stale, names no cause. It is read back as any other
    failure is (below), and when the read shows the line unchanged it is `PushFailed` with the git line `atomic push
    failed`, the refusal's own text, since this push gave no stderr line.
- **Any other failure** (a remote without atomic push, a lost connection, a refused login, a declining hook) leaves
  the remote's state unknown. land's next step is always to read the remote with ls_remote, never to guess from
  git's text. That read tells only the remote's state, never why the push failed:
  - the read fails too: `RemoteUnreachable`, the state unknown. That store's result is the push's failure with
    git's first stderr line from the push (sent, its state unknown), and the remote intent
    closes Failed naming no ref, since land read none (SPEC-oplog "Remote intents": a failed close says nothing of
    the refs it does not name);
  - the read shows the line's branches as they were: `PushFailed {remote, git_line}`, git's first stderr line as
    git wrote it, with no cause named;
  - the read shows each branch the push sent at the id it sent: those branches are present, never created, since
    the read cannot say whose push put them there, and the run goes on to the next remote. When no store shows a
    branch created, the run answers `AlreadyOpen`, though its own push may have made them. Any other state starts
    the next round.
- **Atomic publication is required.** There is no ref-by-ref fallback, so one push never leaves the branches it
  sends half made. That does not make a line whole on a remote (the advertisement limit).
- **Several remotes:** no atomicity across them. Each is written in the policy's order, and each one's result is
  given. A rerun reads every remote first, so the remotes already done need no write. A store read in the run's last
  round with nothing left to write shows that it had nothing to write. A store with something left to write that
  the run stopped before writing to shows it was not reached. Every store is read first, so not reached means not
  written, never not read.

## The plan in the op log
- **Every run is recorded,** through LogOps, with its version, policy commit, remote order, each role's start id,
  and how it ended. The record's form is land's; a reader finds them newest first.
- **A plan** is the record of a run that reached its write step: it made, or tried to make, at least one write.
- **An unfinished plan** is a plan whose run did not end `Opened` or `AlreadyOpen` and that no later run has
  recorded as finished. A run that answers `AlreadyOpen` against it records it as finished.
- **A refusal is never a plan.** A run that ended before its write step (any usage or policy refusal, `NoVersion`,
  `NoTagForVersion`, `LinePartlyOpen`, `PolicyChanged`, `PinConflict` and `CopyConflict` found by the first read,
  an unreadable line record) is recorded with the ending `refused`, and a dry run with the ending `dry-run`. Neither
  is a plan, so refusing again and again never makes a new policy the plan a later run is compared with.
- **A record with no ref move.** A run that writes no ref (a refusal, a dry run, `AlreadyOpen`) records its op through
  LogOps apply with no moves: the op is logged and nothing moves (SPEC-api "The contract suites").
- **This version's last unfinished plan** is the newest unfinished plan for that version, when no plan for that
  version has finished since.
- **A changed policy, before any write.** When this version's last unfinished plan has another policy commit or
  another remote order, and the run was not given `--policy-at`: `PolicyChanged {planned_commit, planned_remotes,
  commit, remotes}`, nothing written. Its next is the plan's pinned form. Giving `--policy-at <the new commit>` by
  hand is the consent to go on under the new policy, and the check lets it through. The op log is per clone; a
  change between two clones is met by the line record itself.
- **A pinned run under a policy since changed.** With `--policy-at` given and the policy at the origin branch's tip
  now differing from it, the run goes on under the pinned policy and adds the line `the policy at <branch> (<id>)
  differs from --policy-at <id>: remotes now <list>`.

## The answer
- **The plan, always given:** the version; each role's branch name and full start id; the policy commit. One
  answer has none: a run with no `--from` and no unfinished plan that cannot read a store before it settles any
  start id answers `RemoteUnreachable` with no plan, since none was settled, and with no next: a pinned next needs
  the settled ids, and land does not hold the words the person typed. Its next, the command as it was given, to
  run again once the store answers, is printed by the cli, which holds them (SPEC-cli 10 "Text"; Coord-land
  #23036).
- **Each branch, per store:** `absent`, `created` (this run's write made it, or the remote answered it pushed),
  `present` (read present and only guarded, or read at the sent id after this run's push failed), `stale`,
  `divergent`, or `unknown` (a dry run only).
- **The outcomes:** `Opened` (at least one branch created in some store; with no `--from`, only when no unfinished
  plan is logged), `AlreadyOpen` (no ref written in any store), and the refusals and failures named above.
  `AlreadyOpen` means this run shows no ref it wrote: its only write it can show is the op log's record. The one
  case where it may have written is a push whose failure was read back with every sent branch at its sent id
  ("A push that fails").
- **Every non-zero answer's next is the pinned form,** for example `ccwuji add-release --version 1.3 --from
  develop=<full id> --from candidate=<full id> --policy-at <full id>`, so a retry never computes the version, the
  start ids or the policy again. Its policy commit is the one this run goes on under: `--policy-at`'s when given,
  since giving it is the consent to go on under that policy ("A changed policy, before any write"), even when an
  unfinished plan has another; else the unfinished plan's; else the one read at the origin branch. So
  `LinePartlyOpen`, `RemoteUnreachable` and the conflicts all pin the same commit. The one next that is not pinned
  is the plan-less `RemoteUnreachable` above.
- **`line_whole_at_read`** is false whenever any remote branch was only guarded: the advertisement limit means a
  guarded sibling may be gone. It is true otherwise. Even true is not a certificate: no answer of add-release
  certifies a line whole, and it makes no read after its push to try. `releases` is the read that tells.

## Discovery
`releases` reads the policy at the origin branch's tip, the local branches (list_refs under `refs/heads/`) and each
publish remote (ls_remote), matches every name to the templates and lists each line found, newest version first.
For each role and store it gives the branch's id, or absent; ancestry only where both ids are already here, since it
fetches nothing. A line is `whole` when the one read of the line record holds every role's branch. That is the only
answer Dan treats as a line observed whole, and it holds at the moment of the read.

## Outside this order
- Removing a line, editing the guard's lists, and cutting over an existing name (`develop` to `develop-X.Y.x`):
  add-release can make the new names beside the old ones. Retargeting the landing pair, the guard, zone bases,
  partner pins, folder configs and Dan's tools is the line switch, held with Q-line-stores.
- Recording a line's parent, setting an upstream, a host's protection rules, default branch or release pages.
- Whether GitHub and GitLab accept `--atomic` is checked on each host before 1.0 (for GitHub, on the hosted-proof
  repository SPEC-cli 02 names).

## Tests
- **ZUT, the plan function, no git:** numbering (`Feature` on 3.2.4 is 3.3, `Major` is 4.0, tags sorted by version,
  the first `base` reaches); `NoVersion` for each kind, deciding with no branch read; each policy check; the pin and
  copy states against `R` and against `P`; every row of "A run with no `--from` at all"; rounds and
  `KeptChanging`; the next's four wordings; `PolicyChanged`, and a refusal never becoming the plan.
- **ZIT (land zone), the steps over git-memory and LogMemory:** a new line made locally and on two remotes; the same
  run again writes nothing; a branch that appears, moves or is deleted between the read and the write (git-memory's
  failure and timing hooks); a guarded remote sibling deleted after the push's advertisement, scripted on the
  stand-in only, and the next run making it again; a run's own scratch refs deleted at the end, and another run's
  left in place; a failed push followed by each of the three reads; the plan rows below.
- **The plan rows** (each also run end to end by cli, SPEC-cli 10):
  - a retry after a failed first push with no line record: a pinned rerun makes develop at A and candidate at B
    after `base` moved to C; a bare `--version` and a bare `Feature` are each `LinePartlyOpen`, naming A, B and the
    first policy commit, never C;
  - a changed policy or remote order: a bare rerun is `PolicyChanged`; the pinned rerun publishes under the first
    policy; `--policy-at` the new commit goes on under it; repeated bare reruns keep naming the first plan;
  - a local copy moved after a failed push: the next keeps the plan's id, the remote is made at it, the copy ahead
    is left;
  - the line record moved after a partial publication: a descendant holds the pin and copies are made at it; an
    unrelated rewrite is `PinConflict` with nothing written to the next remote, even when the record holds every
    branch;
  - a copy behind the plan's id is stale, never `CopyConflict`; one diverged from it is `CopyConflict`;
  - the first-ever line is `Opened`, never `LinePartlyOpen`;
  - `AlreadyOpen` finishes an unfinished plan, so a later policy change is not refused against it;
  - adoption with no logged plan names the adopted id and `new in this run` for a role with none;
  - copies filled is `Opened` listing them; run again, `AlreadyOpen`.
- The two wuji-api contract cases for same-id guards (SPEC-api "Same-id guards") are the gitio lane's, and
  ccvcslib's own two rows are ccvcslib's.
