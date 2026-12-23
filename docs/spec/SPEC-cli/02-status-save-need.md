# WO-cli-2: status, save, save-push, need, absorb

## ccwuji status   (read only: moves no ref, writes no file)
Prints: zone and request; changed and untracked paths (gitio status_paths; none: "no changed or untracked paths";
git's unmerged paths, which Wuji's flow never leaves, as "unmerged: <paths>" only when present; the word "conflicted"
is kept for the paused join below); whether everything is saved, meaning kept as a commit: the folder's tree as
snapshot builds it (snapshot folder_saved_state's `tree`) equals the branch tip's tree, not the snapshot ref's,
with folder_saved_state's `refused`, the files the size cap refused (WO-snapshot-7); whether the zone
has commits the request has not taken in (the zone tip is not an ancestor of the request tip, so a join would rebase;
the folder record's base is not used); a paused join and its conflicted files (join paused_join(git_dir) ->
Option<PausedJoin {commit, request_tip, files}>, WO-join-6; `request_tip` is the request tip the paused join
replays from, which finishes a pending move, 03 item 3); a stalled folder move (the request branch ahead of the folder;
status takes no lock, so a live join between its ref move and its Done record reads as stalled for that moment, and
the next `ccwuji join` waits on the lock and answers already done); overlaps with other open requests (join
overlap), each request's base being its fork point from the zone, merge_base(request tip, zone tip), with its
last snapshot as the tip when it has one; for a set member (a record with partners) the fork is the
record's base instead, so the partners' files are not counted as its own (set members only:
a plain request keeps merge_base, and every one of its answers is as before); gaps (needed paths outside the work
order). `--json` in a request folder adds `base` (the record's base: the commit the request's own commits stand on),
`partners` ({zone, tip} each, empty for a plain request; a request partner adds `request`, ADR 0047) and
`partner_moved` (a partner's side, read as join reads it (SPEC-join WO-join-6), is not the tip recorded; for a zone
partner that is its zone's tip, as before), after `gaps` and before `savings`. The plain lines are unchanged, and
so are attempt folders.
- **What the snapshot leaves out** (ADR 0092). Some changed or untracked paths lie under a folder the snapshot
  leaves out at any depth: `target`, `node_modules`, `.build`, and the config's `build_dirs`. snapshot's
  left_out_by_folder (SPEC-snapshot WO-snapshot-1) finds them from the status paths. When there are any, these
  lines change:
  - After the last path line (the changed line, else the untracked one), a new line: `left out of the snapshot by
    rule, never saved: <paths>`. It is one list of the changed and untracked paths left out, sorted by path, each
    once.
  - The saved line reads `everything else is saved` in place of `everything is saved`. Its unsaved form, `there
    is work not yet saved`, is unchanged.
  - The paths stay in the changed line, since git sees them. JSON adds `left_out` [paths], the same list, empty
    when none, right after `untracked` and before `gaps`.
  - `next:` is chosen as before. These paths never count as unsaved work, since a save cannot keep them.
    That holds for a tracked file under such a folder too, edited or deleted: the snapshot keeps HEAD's entry
    for every path under a left-out folder (SPEC-gitio `snapshot_tree_excluding`), so the saved check needs no
    change, and the folder reads saved while the left-out line names the file. ZIT (cli): a request folder whose
    branch tracks `target/keep.txt`, the file edited: status says `everything else is saved`, names it in the
    left-out line, and its next is not save.
  This holds in request and attempt folders. Without such a path, every line is as before.
`next:` is chosen in this order: join (stalled folder move; undo when the stalled move is an undo's; absorb when it
is an absorb's, ADR 0049; save when it is a keep's, ADR 0073), resolve
(paused join), save (unsaved work), "make your change, then ccwuji save" (no work yet: the branch tip is the record's
base and the folder's tree is the tip's), join (saved, not joined), "wait for the zone's tests" (joined). In an
attempt folder: status runs once its progress read knows attempts: it reports attempt k's own try branch and
saved state, and its `next:` never names join or resolve (refused there): save when unsaved, "make your change,
then ccwuji save" when it has no work yet, otherwise "wait for the harness to keep or drop the attempts". need
stays refused in an attempt folder (exit 3): keep carries only the attempt's commits, not needed paths.
In a zone folder (01: status and resolve are the agent verbs that run there; ADR 0079), status reports only the zone
replay paused there, exit 0 either way (as built). Paused (06): outcome `paused`, the line `paused replay of zone
<z>: <commit> conflicted replaying onto origin <onto>`, each conflicted file, `next: ccwuji resolve`. None: outcome
`not-paused`, the line `zone folder of zone <z>: no paused replay`, `next: nothing to resolve here`. JSON `zone`, and
`paused` {commit, onto, files}, null when there is none. The pause is read with land's decode_zone_replay_state
(SPEC-land 05). A pause file it refuses, or one that cannot be read, is a failure (exit 5) naming it and why, and is
kept.

## ccwuji save "<sentence>"
- First, a pending folder move (a join-rebase's, an undo's, an absorb's or a keep's) is finished, as join does; a refused
  move refuses the save: exit 3, the paths in the way and the next step, nothing committed (the work is in the
  snapshot ref), the folder's index as 03 item 3 says of a refused move.
- With a formatter configured: snapshot_folder_formatted (the config's formatter and timeout), then
  save_from_snapshot from that snapshot. With none: snapshot save, which takes its own snapshot.
- The sentence is one non-blank line; otherwise exit 3 with the rule.
- **What may be saved** (ADR 0031; Bob: "save lists exactly what it saved and refuses files outside
  the request's paths and ignored-by-rule files (secrets, build output) unless named"). The paths save would commit
  are those whose entry differs between the snapshot's tree and the tree of the commit the save is built on (HEAD,
  or the HEAD join read for its save). Before any commit, each is checked:
  - **Outside the request's paths:** not at or under one of the folder record's work-order paths or needed paths.
    A root file counts as outside: it is in the folder to build, not the request's to change. A folder whose
    work-order paths hold `.` (the whole tree, SPEC-folders WO-folders-1) has no path outside them, root files
    included (ADR 0054). ZIT: a save in a request folder made with `.` commits a root file and a new top-level folder.
  - **Matched by the save rule** (an added or modified path; a deletion is not checked against it): the
    config's `save_refuse` (01 "Config"). Unset, the default list, in this order: `**/.env`, `**/.env.*`,
    `!**/.env.example`, `!**/.env.sample`, `**/*.pem`, `**/*.key`, `**/*.p12`, `**/*.pfx`,
    `**/*.keystore`, `**/id_rsa`, `**/id_dsa`, `**/id_ecdsa`, `**/id_ed25519`, `**/.netrc`, `**/.npmrc`,
    `**/.pypirc`, `**/credentials.json`, and build output not already left out: `**/*.o`, `**/*.a`, `**/*.so`,
    `**/*.dylib`, `**/*.dll`, `**/*.exe`, `**/*.class`, `**/*.pyc`, `**/__pycache__/**`. Folders snapshot leaves
    out (`target`, `node_modules`, `.build`, the config's `build_dirs`) and paths git ignores are never saved at all.
  - **Named paths** (ADR 0058): `ccwuji save "<sentence>" --path <path>` (repeatable; a named folder covers what is
    under it; `.` parts are dropped, so `./src` names `src` and `--path .` the whole tree, ADR 0062) commits only
    the named paths, as the snapshot has them. Each is exempt from the outside check, as is everything under a
    named folder. The save rule passes only a path named exactly: a path under a named folder, `--path .`
    included, still meets it and is refused as below, its next naming it (ADR 0075). Every other
    changed path is neither checked nor committed: it stays in the folder, unsaved, and status shows it so; the
    snapshot ref holds the whole folder as always. So a lead closes one unit per commit. No named path changed:
    exit 0, `nothing to save under the named paths`, nothing committed. With no `--path`, save is as before. A
    named path outside the request's paths is not recorded as needed; `ccwuji need <path>` does that. A `--path`
    with no value, an empty one or one starting with `-` is a usage error, exit 2, before anything runs.
  - Otherwise: exit 3, nothing committed, the branch unmoved, the work kept in the snapshot ref. One line per path
    refused, with why (`outside the request's paths` or `matches <pattern>`); next: `ccwuji need <path>` when the
    request needs it; to save it as it is, `ccwuji save "<sentence>" --path <path>` naming with it every other
    path to commit, since only named paths are saved; or take it out of the folder. JSON `refused_paths` [{path,
    why}].
- **What it says it saved:** after the commit line, one line per path in the commit against HEAD, `added <path>`,
  `modified <path>` or `deleted <path>`, in path order; JSON `saved` [{path, change}]. The same list comes back from
  snapshot (SPEC-snapshot WO-snapshot-3), so the answer is the commit, not a second read.
- `ccwuji join` saves by the same rule. A path it refuses refuses the join, exit 3, nothing moved, with the same
  lines and next steps; join has no `--path`, so its next names `ccwuji save "<sentence>" --path <path>`.
- Nothing changed: exit 0, says so. Files the cap refused are listed with the cap, exit 0.
- `next: ccwuji join` in a request folder, with the commit line naming `the request's branch`. In an attempt
  folder, where join and resolve are refused (03), the commit line names `the try branch`, and the next is the one
  `ccwuji status` gives in that folder after the save, read under the save's lock (as built in cli 0.9.4).
- The derived op key is the verb and the folder, with no moves.

Hooks: the save commit is made through gitio commit_with_hooks (SPEC-gitio "Commit hooks"), which runs pre-commit and commit-msg first; a refusal is exit 3, no commit, no branch move, no save op, the index as it was; the safety snapshot taken before it stands, the hook's output shown (01 "Output"). Test: one refusing pre-commit, one refusing commit-msg.

- **A commit git refuses for want of an identity** (ADR 0108). gitio's `GitError::is_identity_unknown` reads git's
  words for it. Such a save (and join's save, which saves by save's rule) is exit 3, outcome `refused`, nothing
  committed, the branch unmoved and the work kept in the safety snapshot.
  - Its lines are init's lines for each missing item (01, "Who commits"). The missing items are read the way init
    reads them, after the refusal.
  - next: `set them, then ccwuji save "<sentence>" again` (join's: `then ccwuji join again`).
  - Test (ZIT): a request folder whose repository loses its identity after init, so save is refused, naming the
    fixes, with nothing committed.

## ccwuji save-push "<sentence>" [--path <path>...]   (ADR 0128)
Saves, then puts the request's branch on the remote and checks that the remote holds it. Bob, relayed by creator: "the command itself
must make the remote push obvious"; bare `ccwuji save` stays local and is unchanged. Dan's checkpoints and an agent's
own checkpoints both use this verb.
- An agent verb, in a request folder only. In an attempt folder it is refused before anything runs: exit 3,
  outcome `refused`, the line `save-push puts a request's branch on the remote; this is an attempt folder; nothing
  ran`, owner `this request`, next `keep or drop the attempts, then ccwuji save-push in the request's folder`. A zone
  folder refuses it as it refuses every agent verb but status and resolve (01).
- **The save step** is `ccwuji save` with the same arguments, unchanged: its lock, rules, lines, JSON and exit codes.
  Any save answer other than exit 0 is save-push's answer, and nothing is pushed. A save that commits, and one that
  finds nothing to save, both go on to the push. So a repeat after a failed push makes no new commit and pushes
  the commit already made. Files the cap refused are listed as save lists them and do not stop the push.
- **The push step** runs after the save's lock is released. It calls land push_checkpoint (SPEC-land 08) with the
  request branch and the tip the save left, read under the save's lock. The remote is the config's `remote`
  (01 "Config"), the same remote publish uses. There is no other key. After save's lines, one more line:
  - Pushed: exit 0, outcome `pushed`, `pushed <ref> to <remote>; <remote> holds <id>`. The next is save's next.
  - AlreadyThere: exit 0, outcome `already-done`, `<ref> on <remote> is already at <id>`. The next is save's next.
  - Failed (the remote could not be read or reached, or git's push failed): exit 5, outcome `failed`, `the commit
    is saved here; pushing <ref> to <remote> failed: <reason>`, next `ccwuji save-push "<sentence>"`.
  - NotVerified: exit 5, outcome `failed`, `pushed <ref> to <remote>, but <remote> holds <remote id, or nothing>;
    the commit is saved here`, next `ccwuji save-push "<sentence>"`.
  - Diverged: exit 3, outcome `refused`, `the commit is saved here; <remote> holds <ref> at <remote id>, which this
    request's branch does not contain and never held; nothing was pushed`, owner `whoever else pushed <ref> to
    <remote>`, next `ask whoever pushed <ref> to <remote>, then ccwuji save-push "<sentence>"`.
  - RemoteRefused: exit 3, outcome `refused`, `the commit is saved here; <remote> refused <ref>: <why>`, owner
    `whoever runs <remote>`, next `fix what <remote> refused, then ccwuji save-push "<sentence>"`.
  The repeat in each next carries the same `--path` flags, through the quoting rule (01 "Output"). `<id>` and
  `<remote id>` are full ids in both forms.
- **No local-only success.** Exit 0 means the remote holds the saved commit, read back after the push. Every other
  answer is non-zero, and the local commit always stands.
- JSON: save's fields, then `push` {remote, ref, id, remote_id, state}. `state` is `pushed`, `already-there`,
  `failed`, `not-verified`, `diverged` or `remote-refused`. `remote_id` is what the remote holds at the end, null
  when it holds nothing. `push` is null when the save step answered on its own.
- undo after a save-push takes back the save, as a save's undo (04). The remote branch is not moved back. The next
  save-push replaces it, since that id is one the op log moved the branch to.
- Tests:
  - ZUT: the line, exit code and next for each push_checkpoint answer, and for a save answer that stops the push.
  - ZIT (cli zone, throwaway repository and a bare remote): a save-push that commits and pushes; a repeat with
    nothing changed answers `already-done`; an unreachable remote is exit 5 with the commit kept, and the repeat
    after fixing it pushes the same id with no new commit; a remote branch moved by another clone is exit 3 and
    stays as it was; a save-push after a join that rebased replaces the request's earlier checkpoint; a remote
    pre-receive hook that refuses is exit 3; an attempt folder is refused with nothing saved.

## ccwuji need <path>... (ADR 0099)
- One or more paths; none is usage (exit 2), the reason `need takes one or more paths`, the usage line `ccwuji need
  <path>... [--key <key>] [--json]`. A path given twice, after cleaning, counts once, where first given: one line
  and one JSON item. That holds only for paths that clean. A refused path has no cleaned form: each is listed as
  typed, and two count once only when their text is the same (`/` and an empty path are two lines), as folders
  lists them.
- Every path is checked first, before any lock: cleaned as now, then looked up at the folder's commit with gitio
  path_kind(tree, path) (WO-gitio-16). `.` is refused in this pass too, with folders' words for it, so no refusal
  waits on `join-<zone>`; folders keeps its own refusal of `.` behind it. A refusal line quotes the path as given
  (`./` or `.//` stays as typed), as folders quotes it, not the cleaned form. Any path refused or not there is exit 3,
  outcome `refused`: one line for each in the order given, refused and missing alike (the line need gives today for
  that refusal), then one `nothing changed` line; next: `ccwuji need` with paths the repository holds at this
  folder's commit. JSON `refused_paths` [{path, why}], as save's, in place of the one-path refusal's `path`; its
  other fields as they are. So a repeat with those paths fixed or dropped does all the rest.
- Then oplog recover under `join-<zone>`, then one folders need_waiting of the whole list, which takes the folders
  lock itself, once; the cli does not hold it too. That is one record write and one sparse-checkout write for the
  call, whatever the number of paths.
- Lines, one per path in the order given: `added <path> to this folder`, or `<path> was already needed by this
  folder`, each followed by `<path> is outside the work order: recorded as a gap` when it is. Exit 0; outcome
  `needed` when any path was added, else `already-done`.
- JSON `paths`: one object per path in that order, {`path`, `added`, `gap`}. It replaces the one-path `path` and
  `gap`.
- `next:` as status would give.
- ZIT (cli zone): need of three paths, one already needed and one outside the work order, gives the three lines and
  the gap line, puts the two new ones in the cone and in the record, and appends two needs.jsonl lines; a list with
  one path not at the folder's commit is exit 3 naming it, with record, cone and needs.jsonl unchanged.

## ccwuji absorb   (ADR 0049)
Folds the folder's unsaved fixes into the request's own commits that last touched those lines (SPEC-join
WO-join-10). An agent verb, in a request folder only; in an attempt folder: exit 3, naming its kind, next `keep or
drop the attempts, then ccwuji absorb in the request's folder` (as built; join and resolve there give the same next
with `ccwuji join`).
- Under `join-<zone>`, after recover. First, a pending folder move is finished, as save finishes one; a refused
  move refuses the absorb: exit 3, as save says it.
- Refused before anything is taken (exit 3, nothing changed): a paused join, next `ccwuji resolve`; attempts of
  this request remaining (AttemptsRemain: folders attempts_left not empty, naming each), next `wait for the harness
  to keep or drop the attempts`.
- The snapshot is taken as save takes it (with the configured formatter), so the work is in the snapshot ref before
  anything moves. Files the cap refused are listed, as save lists them, and stay unsaved.
- The changed paths are save's: snapshot saved_paths(the request tip's tree, the snapshot's tree). Save's rule is
  applied to them with snapshot refused_paths, the SaveRule being save's with no named paths (SPEC-snapshot
  WO-snapshot-3). A path it refuses is left, with save's why, and never folded; absorb takes no `--path`. The paths
  join may fold are the rest. None changed: exit 0, outcome `nothing-to-absorb`, `nothing to absorb`, nothing
  moved.
- join absorb with the record's base, the snapshot's tree and the paths that pass:
  - Absorbed: the folder's index is set to the new tip (gitio set_index); its files are untouched, so what was left
    shows as unsaved. Exit 0, outcome `absorbed`. One line per folded hunk, `folded <path>:<start>,<count> into
    <short id> <subject>` (the first 12 hex digits of the rewritten commit, and its subject), then one per hunk or
    path left, `left <path>[:<start>,<count>]: <why>`: the paths save's rule left first, then join's. next: `ccwuji
    save "<sentence>"` when anything is left, otherwise as status would give.
  - NothingToFold: exit 3, the `left` lines, then `nothing was folded`; nothing moved. next: `ccwuji save
    "<sentence>"`, which keeps the fix as a commit of its own.
  - OwnMerge or Mismatch: exit 3, nothing moved; next: `ccwuji save "<sentence>"`. join's answers carry no text,
    so the words are cli's. OwnMerge: `commit <id> of this request has more than one parent, so absorb rewrites
    nothing; nothing moved`. Mismatch, which only a fault reaches (SPEC-join WO-join-10 "The check"): `the
    rewritten commits do not match the fix at <paths>; nothing moved`.
  - join absorb's other refusals (ADR 0056), with absorb's own report, never join's: ZoneMissing and Oplog
    Protected: exit 3, owned by the zone coordinator, next `ask the zone coordinator`. RequestMissing and the Replay
    refusals (MergeCommit, RootCommit, EmptyAuthorDate): exit 3, owned by this request, next `ccwuji save
    "<sentence>"`. OpFailed: exit 5, as join's. Each exit 3 prints one line of cli's own, never join's error text,
    worded as OwnMerge's: `<what>, so absorb rewrites nothing; nothing moved`, where `<what>` is
    - ZoneMissing: `zone ref <ref> does not exist`;
    - Protected: `<ref> is protected by <by>`;
    - RequestMissing: `request ref <ref> does not exist`;
    - MergeCommit, RootCommit, EmptyAuthorDate: `commit <id> of this request has more than one parent`, `... has
      no parent`, `... has an empty author date`.
    `<ref>` is the full ref name the refusal carries; `<id>`, here and in OwnMerge, is the first 12 hex digits.
  - Every exit 3 of absorb is outcome `refused`, owned by this request, except ZoneMissing and Protected (above).
- JSON `from`, `to`, `folded` [{path, start, count, commit, into}], `left` [{path, start, count, why}] (start and
  count null for a path left whole).
- A kill between join's op and the index move leaves a pending move: the detector knows `absorb` (03 item 3), and
  finishes it with set_index to the op's new tip, never with move_folder_with_receipts, so no file is touched. status reports it
  with next `ccwuji absorb`, which finishes it first. Its undo is a save's (04).

## Tests
ZUT: the `next:` choice over the state table; rendering both forms; absorb's lines and next for each answer.
ZIT (cli zone, ADR 0049): absorb in a request folder of two saved commits folds a fix into each, leaves a new line
unsaved, keeps every file as it was, and its undo puts the index back with the files unchanged; a kill between the
op and the index move is finished by the next absorb.
RIT (Nagatha, cli_rit): each verb in a request folder made by the landing verbs; status in a folder with a paused join.
