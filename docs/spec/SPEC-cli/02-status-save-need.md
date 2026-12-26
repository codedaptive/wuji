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
base and the folder's tree is the tip's), join (saved, not joined), "nothing to do: the request is on the zone" (joined; ADR 0156). In an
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

## ccwuji save-push ["<sentence>" [--path <path>...]]   (ADR 0128)
Puts the request's branch on the checkpoint remote and checks that the remote holds it. With a sentence it saves
first. Bob, relayed by creator: "the command itself must make the remote push obvious"; bare `ccwuji save` stays
local and is unchanged. Dan's checkpoints and an agent's own checkpoints both use this verb, and its words and JSON
are the ones Dan's ADR 0196 section 32 binds to.
- **In a checkout** (SPEC-checkouts, ADR 0162) it puts the checkout's own branch on the checkpoint remote, the same
  way. Its lock is `join-<parent>`, as the checkout's save takes it; "this request" in the lines below reads "this
  checkout", "the zone's coordinator" reads "whoever made this checkout", and `ref` is the checkout's branch.
- An agent verb, in a request folder or a checkout; the actor is the record's, as save's is (01). `--path` with no sentence
  is a usage error, exit 2, before anything runs. Refused before anything runs, with nothing saved or pushed:
  - In an attempt folder: exit 3, outcome `refused`, the line `save-push puts a request's branch on the remote; this
    is an attempt folder; nothing ran`, owner `this request`, next `keep or drop the attempts, then ccwuji save-push
    in the request's folder`.
  - With no `checkpoint_remote` in the config (01 "Config"): exit 2, outcome `no-remote`, the line `the Wuji config
    names no checkpoint_remote, so save-push has nowhere to push; nothing ran`, owner `whoever set up Wuji in this
    repository`, next `set it with ccwuji init and --checkpoint-remote <name>, then ccwuji save-push`. A missing
    remote is never a success, and the agent can still keep its work with `ccwuji save`.
  - A zone folder refuses it as it refuses every agent verb but status and resolve (01).
- **With a sentence, the save step** is `ccwuji save` with the same arguments, unchanged: its lock, rules, lines,
  JSON fields and exit codes. Any save answer other than exit 0 is save-push's answer, and nothing is pushed. A save
  that commits, and one that finds nothing to save, both go on to the push. Files the cap refused are listed as
  save lists them and do not stop the push.
- **With no sentence, nothing is saved.** Under `join-<zone>`, after recover, as save takes it: a pending folder
  move is finished as save finishes one (a refused move refuses save-push, exit 3, as it refuses save), then the
  branch tip is read. No snapshot is taken and nothing is committed. The push sends the tip as it is: the last
  saved commit, or the branch as cut in a folder with no save yet. So a repeat after a failed push is `ccwuji
  save-push` with no sentence, and it makes no commit.
- **Unsaved paths.** After the save step, or in its place, the paths `ccwuji status` counts as unsaved work are
  read (gitio status_paths), in path order, each once: its changed and untracked paths, leaving out those it
  lists as left out of the snapshot by rule (above), which never count as unsaved (ADR 0154). These are in no commit and are not pushed.
  When there are any, one line follows save's lines: `not saved, so not pushed: <paths>`.
- **A git failure reading the tip or the unsaved paths**, after the save step: exit 5, outcome `failed`, as any git
  failure is (01), the line `the commit is saved here; reading <ref> before the push failed: <error>` when this
  run's save step made a commit. With no sentence, or when the save step made none, nothing was saved by this
  run and the tip could not be read, so the line is `reading <ref> before the push failed: <error>` (ADR 0154). Next
  `ccwuji save-push`. Nothing is pushed, and a commit the save step made stands. JSON `remote` and `ref` are
  given, `remote_commit` and `kept` are null, and `reason` is the error's text.
- **The push step** runs after the lock is released. It calls land push_branch (SPEC-land 08) with
  `checkpoint_remote` and the plan {kind `save-push`, the folder's branch, the tip read under the lock, kept
  `refs/wuji/checkpoints/<zone>/<request>/` in a request folder or `refs/wuji/kept/<branch name>/` in a checkout}.
  Its lines come next:
  - Pushed: exit 0, outcome `pushed`, `pushed <ref> to <remote>; <remote> holds <id>`. When the old checkpoint was
    kept, a line before it: `kept <remote>'s earlier <ref> at <kept ref>`.
  - AlreadyThere: exit 0, outcome `already-pushed`, `<ref> on <remote> is already at <id>`.
  - RemoteAhead: exit 5, outcome `push-failed`, `the commit is saved here; <remote> holds <ref> at <remote id>,
    which already contains <tip>; nothing was pushed`, next `ccwuji save-push`. save-push's plan always has `kept`
    Some, and push_branch answers RemoteAhead only with `kept` None (SPEC-land 08 "Decide"), so save-push never
    meets it. The arm is worded because BranchPush has it. JSON `remote_commit` is the remote id.
  - Unreachable: exit 5, outcome `remote-unreachable`, `the commit is saved here; <remote> could not be reached:
    <git's first stderr line>`, next `ccwuji save-push`.
  - Failed: exit 5, outcome `push-failed`, `the commit is saved here; pushing <ref> to <remote> failed: <reason>`,
    next `ccwuji save-push`.
  - NotVerified: exit 5, outcome `check-mismatch`, `pushed <ref> to <remote>, but <remote> holds <remote id, or
    nothing>; the commit is saved here`, next `ccwuji save-push`.
  - Diverged: exit 3, outcome `remote-diverged`, `the commit is saved here; <remote> holds <ref> at <remote id>,
    which is not this request's last checkpoint and is not in this branch; nothing was pushed`, owner `whoever
    else pushed <ref> to <remote>`, next `ask whoever pushed <ref> to <remote>, then ccwuji save-push`.
    - With no remote id, when the remote's ref was deleted between the read and the push: `the commit is saved
      here; <ref> was deleted from <remote> while this ran; nothing was pushed`. Same outcome, exit and owner; next
      `ccwuji save-push`, which then pushes with lease Absent. JSON `remote_commit` is null.
    - When the remote holds this request's last checkpoint but this repository no longer has that commit (SPEC-land
      08): `the commit is saved here; <remote> holds <ref> at <remote id>, this request's last checkpoint, but that
      commit is no longer in this repository, so it cannot be kept; nothing was pushed`. Same outcome and exit.
      Owner `this request`; next `ask the zone's coordinator; nothing on <remote> was changed`.
  - RemoteRefused: exit 3, outcome `push-refused`, `the commit is saved here; <remote> refused <ref>: <why>`, owner
    `whoever runs <remote>`, next `fix what <remote> refused, then ccwuji save-push`.
  - LocalHookRefused: exit 3, outcome `push-refused`, `the commit is saved here; this repository's pre-push hook
    refused the push to <remote>; nothing was pushed`, then one `output: <line>` per line the hook wrote, as 01
    gives a commit hook's. Owner `whoever maintains the pre-push hook`, next `fix what it reports, then ccwuji
    save-push`.
  On exit 0 the next is the one `ccwuji status` gives in the folder after the push: save when unsaved paths remain,
  else join, and so on (02 status). A failure's repeat takes no sentence, since the commit is already made.
  `<id>` and `<remote id>` are full ids in both forms.
- **No local-only success.** Exit 0 means the remote holds the branch's tip, read back after the push. Every other
  answer is non-zero, and a commit the save step made always stands.
- **JSON.** One object: {verb: `save-push`, ok, outcome, next}, then save's own fields when a sentence was given
  (finished_move_from, finished_move_to, written, change_id, refused, cap), then the fields Dan binds to:
  - `saved`: save's [{path, change}] for the commit this run made; empty with no sentence or nothing to save.
  - `commit`: the commit pushed, the branch tip (save's `commit` when a sentence was given).
  - `remote`: the checkpoint remote's name; null for `no-remote`.
  - `ref`: the full ref name pushed.
  - `remote_commit`: what the remote holds for `ref` at the end, null when nothing or not read.
  - `unsaved`: the unsaved paths above, [] when none.
  - `kept`: the kept ref's name when one was pushed this run, else null.
  - `reason`: for remote-unreachable, git's whole stderr as gitio gives it (push_branch's Unreachable reason),
    trimmed of its last line break. The plain line shows only its first line, and for a one-line stderr, as in the
    failure example below, the two are the same. For push-failed, the error's text as push_branch's Failed
    carries it. For push-refused, the remote's why, or the hook's output. Otherwise null.
  When save-push stops before the push (the save step's own answer, or a refusal above), `remote_commit` and
  `kept` are null, and `remote` and `ref` are given when known. The attempt-folder refusal and `no-remote` run
  nothing, so their `saved` is [] and their `commit` is null: no tip was read.
  Examples (ids shortened here only; the verb prints them in full):
  - Success: `{"verb":"save-push","ok":true,"outcome":"pushed","next":"ccwuji join","finished_move_from":null,
    "finished_move_to":null,"written":true,"change_id":"nsrr…","refused":[],"cap":null,
    "saved":[{"path":"src/a.rs","change":"modified"}],"commit":"9f2c…","remote":"cloud",
    "ref":"refs/heads/req/cli/save-push","remote_commit":"9f2c…","unsaved":[],"kept":null,"reason":null}`
  - Failure, a repeat with no sentence: `{"verb":"save-push","ok":false,"outcome":"remote-unreachable",
    "next":"ccwuji save-push","saved":[],"commit":"9f2c…","remote":"cloud","ref":"refs/heads/req/cli/save-push",
    "remote_commit":null,"unsaved":["notes.txt"],"kept":null,
    "reason":"fatal: unable to access 'https://git.example/x.git/': Could not resolve host: git.example"}`
  The exit code and `ok` decide; `outcome` names the answer.
- undo after a save-push takes back the save, as a save's undo (04): the save-push's op record is marked with the
  remote, so undo passes over it (SPEC-oplog WO-oplog-2). The remote branch is not moved back. The next
  save-push moves it and keeps the undone commit at the kept ref, since that commit is the last verified
  checkpoint.
- Tests:
  - ZUT: the lines, exit code, next and JSON for each push_branch answer, for a save answer that stops the
    push, for the two refusals before it, and for `--path` with no sentence.
  - ZIT (cli zone, throwaway repository and a bare remote):
    - the first `ccwuji save-push` in a freshly cut folder, with no sentence, creates the remote branch at the cut,
      exit 0;
    - with a sentence it commits and pushes; then a repeat with no sentence answers `already-pushed`;
    - with no sentence and an edited file, nothing is committed, the saved tip is pushed, and `unsaved` names the
      file;
    - a missing path as the remote is exit 5 `remote-unreachable` with the commit kept, and `ccwuji save-push`
      after fixing it pushes the same id with no new commit;
    - a remote branch moved by another clone is exit 3 `remote-diverged`, and it stays as it was;
    - a second save-push after a join that rebased moves the remote branch and keeps the earlier checkpoint at
      `refs/wuji/checkpoints/<zone>/<request>/<id>`;
    - a refusing remote pre-receive hook, and a refusing local pre-push hook, are each exit 3 `push-refused`;
    - no `checkpoint_remote` is exit 2 `no-remote` with nothing saved; an attempt folder is refused with nothing
      saved;
    - save, save-push, then `ccwuji undo` takes back the save: the branch is at the tip before the save, the work
      shows as unsaved, and the remote branch is where the push left it.
  - **Hosted proof** (validation, cli's; Bob approved it, relayed by creator). The ZIT cases above run once more
    against a real hosted repository before rollout. They cover the atomic kept ref, a third party's push answered
    `remote-diverged` and left on the remote, and the retry. This is test routing only: the verb's contract is as
    above.
    - **The target is derived from the fork under test, never assumed.** The owner is the first path segment of
      the Wuji checkout's `origin` URL. That URL may be in SSH form (`git@<host>:<owner>/<repo>[.git]`, the host an
      ssh alias included), `ssh://[user@]<host>/<owner>/<repo>[.git]`, or HTTPS (`https://[user@]<host>/<owner>/<repo>[.git]`).
      The target is `<owner>/wuji-checkpoint-test` on the same host, in the same form. So `johnb/wuji` gives
      `johnb/wuji-checkpoint-test`, and an org fork gives the org's.
    - **The URL is read as git reads it.** With no `://`, a colon before the first slash makes it SSH form. On
      Windows, a drive letter (`d:/dir/wuji`) is a local path instead, as git takes it there. On Unix,
      `d:/dir/wuji` names the ssh host alias `d`.
    - **The host is github.com.** An `ssh://` or HTTPS URL must name github.com itself. One that names another host
      is not run, `not run: <host> is not github.com`, before gh or git is asked anything. An SSH-form host, an alias
      included, must resolve there: `ssh -G <host>` gives the hostname `github.com` or `ssh.github.com`. Otherwise
      the proof is not run.
    - **HTTPS keeps its user.** The target keeps the origin's `user@`, as the same form says. An origin URL holding a
      password (`user:<secret>@`) is not run: the proof never copies a secret into a config.
    - **A clone with no hosted origin** (no `origin`, or a local path) needs `WUJI_CHECKPOINT_TEST_OWNER`, with the
      target `https://github.com/<owner>/wuji-checkpoint-test.git`. When the variable is set and an owner can also
      be derived, the two must agree.
    - **Never a fallback.** No default owner exists: not the upstream, not a CI base organisation, not codedaptive.
    - **Checked before any write.** The target's repository name is exactly `wuji-checkpoint-test`, and it is not
      the fork itself. GitHub answers (`gh api repos/<owner>/wuji-checkpoint-test`) that it exists and is private.
      `git ls-remote` on it succeeds.
    - **Otherwise the proof is not run.** That covers an owner that is missing, ambiguous (more or fewer path
      segments than owner and repository, or the variable and the URL disagreeing), a target that is absent or not
      private, and no access. The proof then answers `not run: <why>`, pushes nothing and claims no pass.
    - **Credentials.** The proof uses the running machine's own git and gh credential setup, as is, and never reads,
      prints, stores or passes a token. It runs only when asked by hand (`WUJI_HOSTED_PROOF=1`), never in the default
      suite. A CI job for a fork it does not trust gets no credentials, so it answers not run.
    - **Prompts.** git runs with `GIT_TERMINAL_PROMPT=0` and no input, so it never waits on its own credential
      prompt. The proof adds no ssh option, since the machine's ssh setup is used as is. A host-key or passphrase
      prompt that ssh raises itself reads the terminal the run was started from, where the person who set
      `WUJI_HOSTED_PROOF=1` answers it. With no terminal, ssh fails and the proof is not run.
    - **Kept apart from production.** Each case makes its own throwaway local repository whose Wuji config names the
      test target as `checkpoint_remote`. It never reads or writes any other repository's config. Its refs are named
      by a run id (zone `proof-<run id>`), so runs never meet. They stay on the test repository while remote deletion
      is held.
    - **Its own tests** (ZUT, the derivation as data): a user fork; an org fork in SSH-alias form; HTTPS with and
      without `.git`; HTTPS with a user, kept, and with a password, not run; a one-letter host on Unix read as an
      ssh alias; a local clone with the variable set; a local clone without it, answering not run; the variable
      and the URL disagreeing, answering not run; and no case ever giving codedaptive or the upstream unless the
      fork's own URL names it.
    - The proof's report names the order it ran for, each case's result, and the refs it wrote.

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
    Protected: exit 3, owned by the zone's coordinator, next `ask the zone's coordinator`. RequestMissing and the Replay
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
