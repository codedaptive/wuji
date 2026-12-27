# WO-cli-6: landing verbs (for the landing script; `--actor` required; all under lock `land`; `guard-hook` excepted, see below)

| Verb | Calls | Exit |
|---|---|---|
| `ccwuji squash <zone>` | land squash | 0 with change ID and commit; 1 on conflict |
| `ccwuji squash <zone> --message <text>` | land squash with the caller's message | as `ccwuji squash` |
| `ccwuji squash <zone> --fix <request> [--message <text>]` (ADR 0050) | land squash_part_with_commit_hooks with Fix (SPEC-land 12): the squash that is out, made again from its own source and the fix's request, which has joined the zone | 0 as `ccwuji squash`, with the line `folded <request> into <change ID>`; when the zone was put in a new order, the line `zone/<zone> moved from <old> to <new>: the fix now sits on the squash's source` (JSON: `zone` stays the zone's name, as `ccwuji squash` gives it, and `zone_move` is {old, new}, null when not moved). 1: the zone's changes conflict with origin, as `ccwuji squash`; or ReorderConflicted, naming the commit, its request and the files, next `ccwuji squash <zone>` (the whole zone, to be reviewed again). 3, nothing moved: NotJoined (next `ccwuji join` in the fix's folder, then repeat), NoSquashOut and SourceNotInZone (next `ccwuji squash <zone>`), Landing (next: publish or back out first, as withdraw's), MergeInZone, ReorderMismatch (next `ccwuji squash <zone>`) |
| `ccwuji squash <zone> --without <request>... [--message <text>]` (ADR 0050) | land squash_part_with_commit_hooks with Without (SPEC-land 12): the zone's work less the named requests, held back while they wait on another zone | 0 as `ccwuji squash`, with the line `held back <request>, ...`; the zone line as `--fix`'s when it moved, ending `the held work now sits above the squash's source`. 1: as `ccwuji squash`; or ReorderConflicted, naming the commit, its request and the files, next `ccwuji squash <zone> --without <each held request> --without <its request>` (hold it back too), or `ccwuji squash <zone>` when the commit carries no request. 3, nothing moved: NotJoined (next: name a request joined to the zone since origin), Landing, MergeInZone, ReorderMismatch, each as `--fix`'s |
| `ccwuji squash <zone> --only <request> [--message <text>]` (ADR 0101) | land squash_request_with_commit_hooks (SPEC-land 13) with the request's branch and base from its folder record, as join reads them (03), and the config's receipts: the request's work alone, squashed onto origin under `refs/wuji/request-squash/<zone>/<request>`, the zone and its squash left as they are | 0 as `ccwuji squash`, with the line `squashed <zone>/<request> alone at refs/wuji/request-squash/<zone>/<request>` (JSON adds `request` and `ref`, the full ref name); where `ccwuji squash` names the zone tip it squashes, this names the request commit it squashes, the squash's source (its `Wuji-Squash-Of`, SPEC-land 13), never the zone tip; Nothing as `ccwuji squash`'s. 1 ReplayConflicted: `commit <commit> of <zone>/<request> does not apply to origin without the zone's other work`, its files listed, nothing moved, next `ccwuji squash <zone>` (it lands with its zone's squash). 3, nothing moved: no folder record for the request in the zone (`<zone>/<request> is not a request of zone <zone>`, owner the harness that makes Wuji folders, next: name a request of the zone); MergeInRequest: `commit <commit> of <zone>/<request> is a merge, so it cannot be squashed alone`, next `ccwuji squash <zone>` (as built); Landing, as `--fix`'s |
| `ccwuji withdraw <zone>` (JSON `withdrawn`) | land withdraw | 0 withdrawn, naming the commit, or nothing to withdraw; 3 published or landing |
| `ccwuji withdraw <zone> --only <request>` (ADR 0101) | land withdraw_request (SPEC-land 13) | as `ccwuji withdraw`, for `refs/wuji/request-squash/<zone>/<request>`; its JSON adds `request` (plain withdraw's is unchanged; as built) |
| `ccwuji would-merge <commit or change ID>` | land would_merge | 0 yes; 1 no, files listed |
| `ccwuji would-merge <commit or change ID> [--with <commit or change ID>]...` (SPEC-land 01 would_merge_with) | land would_merge_with: the squash onto integration, then each `--with` in the order given onto the step before | 0 every step merges, one line per step, next `ccwuji land` for each in order; 1 at the first conflicting step, naming the step and its change and listing its files; JSON adds `step {number, commit}` when conflicted. Says no ref moved, never "no commit written": the trial's merge commits are reached by nothing. No tokens-saved line |
| `ccwuji rereview <reviewed commit> <new commit>` | land rereview | 0, the diff on stdout |
| `ccwuji commit-files <path>... [--message <text>]` (JSON commit, ref, moved, paths, and `staged` (the paths) only on a `same` that names a stopped run's paths) | In the integration folder: under `land`, land commit_files_with_commit_hooks (SPEC-land 03). In a zone folder: under `join-<z>`; the folder's place is read from its index against the zone values in the op log (as refresh does); at the tip, a marker `<folder git dir>/wuji-commit-files-pending` (the tip, then the paths) is written, snapshot commit_paths runs onto the tip, and one `commit-files` op moves zone/<z>; the marker goes after the answer. A request or attempt folder: refused, next `ccwuji save`. Default message `commit-files: <paths joined by ", ">`; a blank `--message` is exit 2 | 0 committed, or `same` with nothing moved. 3 refused: a zone folder on a partner merge (its record's `merge`, SPEC-folders WO-folders-9; ADR 0047), before anything is read or written, since named paths there would carry partner content onto the zone (next `ccwuji folder refresh <path>`); a zone folder behind the tip (next `ccwuji folder refresh`); its index holding staged changes, including the caller's own `git add` of a named path, unless the marker shows this folder's own stopped run; a moved tip after a stopped run. Integration: NotLanding (next `ccwuji land`), NotLanded, FolderOffTip. Named paths go as the folder has them. A `same` after a stopped run whose files were reverted keeps the marker while the index still holds that run's paths, names those paths, and gives the next step `git restore --staged -- <paths>` (the index back to HEAD, the zone tip; files untouched); the repeat after it removes the marker |
| `ccwuji land <commit>` | land land_batch_checked with the config's rule (SPEC-land 03 and 10), then moves the integration folder if one exists. A batch: each further `ccwuji land` before `ccwuji publish` merges onto the batch's tip (SPEC-land 03); the answer says which member it is (`landed 2 of the batch`; JSON `batch` [change IDs in landing order]), read with land read_landing_batch after the Landed | 0 landed, next `ccwuji publish --actor <name>, or ccwuji back-out --actor <name>` (VCS steps only: which to run is the caller's, ADR 0156); 1 conflict (integration and the batch unchanged; next: back to the zone, then land the batch's next squash); 4 busy (integration neither at origin nor at the batch's tip); 3 refused, zone already in the batch (ZoneInBatch: the zone and the member's change ID; next: publish or back out first); 3 refused when the integration branch is missing, read before anything is written: `refs/heads/<integration> does not exist; nothing was written and no ref moved`, owner the repository's branches, next `create refs/heads/<integration>, then repeat the same command` (one text with squash's RefMissing); a read git fails, or one made after a ref moved, stays 5 `git could not read the integration branch <integration>`; 3 NoRule or EvidenceMissing, with SPEC-land 10's text and next, nothing written; a refused move of the integration folder after the landing: the landing stands, and if another zone appends to the batch meanwhile a repeat of `ccwuji land` cannot finish it, so next says clear the paths in the way (as lines 47-50 say for any refused move), then `ccwuji back-out` (whose own move meets the same paths), then land again each squash that stands; 2 usage or configuration (not a repository, a missing config, a missing or foreign guard.json) |
| `ccwuji land <commit> --resolution <commit>` (ADR 0083) | land land_batch_checked_with_resolution with the config's rule and receipts (SPEC-land 03 "A landing on a resolution"), then moves the integration folder as `ccwuji land` does. Both words are commit ids, each resolved as land's `<commit>` is | 0 landed, as `ccwuji land`'s, with the line `landed on the resolution <resolution>` and JSON `resolution`, the commit id (land answers no paths: Landed carries only integration, and read_landing_resolutions only the change ID and the commit, SPEC-land 03); a repeat answers Landed as `ccwuji land`'s does. 3 NotConflicted (outcome `not-conflicted`): `<commit> lands without a conflict, so it takes no resolution; nothing was landed`, next `ccwuji land <commit>`. 3 OutsideConflicts (outcome `outside-conflicts`): `the resolution <resolution> differs from the landing merge outside its conflicted files, at <paths>; nothing was landed`, owner whoever made the resolution, next: make the resolution from the landing merge, changing only its conflicted files, then repeat; JSON `paths`. Busy, ZoneInBatch, NoRule, EvidenceMissing (the squash's evidence, as `ccwuji land`'s) and the integration folder's move: as `ccwuji land`'s, but a next that repeats the landing repeats it with its resolution, `ccwuji land <commit> --resolution <resolution>` (as built): Busy's, ZoneInBatch's and EvidenceMissing's, and those of a run stopped at an integration folder move, whether finishing an earlier run's move or before its own. A plain repeat would land without the resolution and conflict. 2 usage: `--resolution` with no commit or given twice |
| `ccwuji back-out` | land back_out_batch, integration folder moved back. Names every member backed out, in landing order (JSON `backed_out` [change IDs]; `change_id`, the newest member's, kept); next: land again the squashes that stand, in the same order | 0 |
| `ccwuji publish [--catch-up]` | land publish_with_push_judged_recorded (SPEC-land 04) with the config's rule (SPEC-land 10), and catch_up under `--catch-up` (ADR 0059), once for the whole batch: one push, each member's squash ref deleted (SPEC-land 04); next names `ccwuji after-publish` once for each published zone (read with land read_landing_batch before the land call, since publish removes the state); a request member (land read_landing_requests, read with read_landing_batch; SPEC-land 13, ADR 0101) publishes no zone, so its zone is named with `--move <zone>` on that next's first `ccwuji after-publish` line (as built; a batch never holds both a zone's squash and one of its requests', SPEC-land 03 ZoneInBatch), or, when the batch published no zone squash, in one `ccwuji after-publish --move <zone>...`; each member landed on a resolution (land read_landing_resolutions, read before the land call with read_landing_batch, SPEC-land 03, ADR 0083) adds the line `<change id> was landed on the resolution <commit>`, JSON `resolutions` [{change_id, commit}], empty when none; on OriginMoved the integration folder moves with integration onto the fetched origin, as back-out moves it | 0 published; 3 refused, origin moved, nothing published (says: land again); 3 NoRule or EvidenceMissing, with SPEC-land 10's text and next, nothing pushed; 3 a missing integration branch read before anything is written, as `ccwuji land`'s (5 for a failed read, or one after a ref moved); 3 OriginUnevidenced: the remote's commit `<found>` was published without the `publish` names listed, the local origin branch kept and nothing backed out, next `ccwuji evidence add <name> <found>` for each name, then `ccwuji publish` again; 3 RemoteBehind (ADR 0059, outcome `remote-behind`): the remote's `<found>` is behind the local origin `<expected>`, which holds commits never pushed (a remote with no origin branch is said so, `found` null), nothing pushed or moved, the landing still in flight, owner whoever publishes this repository, next `ccwuji publish --catch-up` to push them with this batch, once they are meant for the remote; 3 RemoteDiverged (outcome `remote-diverged`): the remote's `<found>` and the local origin `<expected>` have each moved apart, nothing pushed or moved, the landing still in flight, same owner, next: decide which line stands (Wuji moves origin only forward), then `ccwuji publish`. JSON on both: `found`, `expected`, `pushed` false; 5 PushNotRecorded (SPEC-land 04 "A push not recorded"): `the push ran (pushed | refused) but the op log did not record it`, next `ccwuji publish`; 3 PushRefused (SPEC-land 04, ADR 0121), outcome `push-refused`: the remote refused `<refname>` with its refusal, a Push refusal in publish-hotfix's words and a Guard refusal (a guarded origin on this machine, its rule's gap or its guard's why) as is (ADR 0114), the remote's branch still at the landing's starting origin and the landing still in flight, JSON `refname`, `refusal`, `pushed` false, next: what the refusal names, then `ccwuji publish`; 4 the `land` lock of a guarded origin on this machine held, naming the holder and since when, next: repeat; 5 a git that failed while reading or pushing names that git and its stderr as gitio gives them, never only `git failed`. Into a guarded origin on this machine the batch is written into the origin itself (SPEC-land 04), and the answers are the same. `--catch-up` (JSON as publish's) changes only the RemoteBehind case: the push leases at `<found>` (SPEC-land 04). `--no-push` and `--catch-up` are each given at most once, and any other word is usage (exit 2) |
| `ccwuji evidence add <name> <commit or change ID> [--detail <text>] [--file <path>]` (ADR 0031) | land record_evidence (SPEC-land 10), under lock `land`; a bad name or detail is refused before the lock is taken and before git runs. `--file`: the record's file is named by the path's last component and holds its bytes | 0 recorded, or already recorded the same; 3 a different record stands for that name and commit (named), a bad name (BadName), or a detail with a line break (BadDetail); 2 a `--file` that cannot be read, naming the path; 5 git or the op log failed (Git, Oplog); the plain answer names the ref; JSON `ref`, `record` |
| `ccwuji evidence list <commit or change ID>` (ADR 0031) | land evidence_for, and the rule from the config (land missing_evidence) | read only: no lock, no op; 0 on every listing; 3 refused, the word names no commit; 5 git could not read the evidence. One line per record (name, actor, time, detail), then each rule name still missing for that commit, as land or publish would check it. With no `evidence` key the records are followed by NoRule's line, "no evidence rule is set", and its next (SPEC-land 10); with both lists empty, by "no evidence required by this repository's rule"; JSON `records`, `missing` |
| `ccwuji publish --no-push [--catch-up]` (JSON `pushed`, false here, true on a plain publish) | land publish_with_push_judged_recorded with push off: the local origin branch only (SPEC-land 04); the remote is never read, so `--catch-up` is accepted and changes nothing; on OriginMoved the integration folder moves back as on a plain publish | 0 published; 3 refused, local origin moved, nothing published (says: land again); 3 NoRule or EvidenceMissing, and 3 a missing integration branch, as a plain publish |
| `ccwuji after-publish <zone> [--move <zone>]...` | land after_publish_pausing, then each named zone's folder brought to its branch tip, then a zone left in place paused in its zone folder (ADR 0079, below) | 0; zones left in place are listed, each with its pause when one was written; paused zones are listed and left; 3 when a zone folder's move is refused |
| `ccwuji publish-hotfix <commit> [--no-push] [--catch-up]` (SPEC-land 11, ADR 0048, ADR 0059) | land publish_hotfix_recorded (SPEC-land 11) with the config's rule and its `hotfix` list, and catch_up under `--catch-up`; when integration followed, the integration folder moves with it as publish moves it | 0 published (JSON `pushed`, `integration_followed`), with a landing in flight the line `the landing in flight stays; its publish will land it again on the new origin`; next: `ccwuji after-publish --move <zone>...` for the zones. 3 NotOnOrigin, naming the commit's parents and origin's tip (next: put the fix on origin's tip, then repeat); 3 NoRule (next `ccwuji init ... --require-hotfix <name> --replace`); 3 EvidenceMissing, with SPEC-land 10's text and next; 3 a missing integration branch read before its push, as `ccwuji land`'s (5 for a failed read, or one after its push); 3 OriginMoved, the local origin caught up to the remote's `<found>` and nothing backed out (next: put the fix on `<found>`, then repeat); 3 OriginUnevidenced, as publish's; 3 RemoteBehind and RemoteDiverged, as publish's (outcomes `remote-behind`, `remote-diverged`, JSON `found`, `expected`, `pushed` false), `<expected>` being the local origin, with RemoteBehind's next `ccwuji publish-hotfix <commit> --catch-up` to push the unpushed commits with the fix, once they are meant for the remote; 5 PushNotRecorded, as publish's; 3 PushRefused (SPEC-land 11, ADR 0106), outcome `push-refused`, the line `<remote> refused <refname>: <refusal>`, where a Push refusal is worded as publish's PushRefusal and a Guard refusal is the guard's text as is (ADR 0114), JSON `refname`, `refusal`, `pushed` false, next: what the refusal names, then repeat; 4 the `land` lock of a guarded origin on this machine held, naming the holder and since when, next: repeat. Into a guarded origin on this machine the hotfix is written into the origin itself (SPEC-land 11), and the answers are the same. `--catch-up` changes only the RemoteBehind case, and nothing with `--no-push`; each word is given at most once |
| `ccwuji promote <branch> <commit>` (ADR 0103) | land promote (SPEC-land 14): a protected branch fast-forwarded to `<commit>` and pushed to the config's remote, under lock `land`; it moves no folder | 0 promoted, the line `<branch> moved from <old> to <commit> and pushed` (`from nothing` when promote created it; `pushed` or `already on <remote>`), JSON `branch`, `from` (null when created), `to`, `pushed`; 0 pushed, outcome `pushed` (the local branch already holds `<commit>`, only the remote moved): `<branch> already holds <commit> here; pushed to <remote> from <from>` (`from nothing` when promote created it there), JSON `branch`, `from` (the remote's old value, null when created), `to`, `pushed` true; 0 held, outcome `held`: `<branch> already holds <commit>, here and on <remote>; nothing moved or pushed`, JSON as promoted with `pushed` false; 3 NotProtected: `<branch> is not a protected branch of this repository`, nothing moved, owner whoever sets up Wuji in this repository, next `ccwuji guard install --protect <branch>`, given with every branch already listed (`--protect` replaces the list), and with `--chain <chain>` when guard.json has one and `--actor <name>` (as built); for the integration branch the next is instead `nothing to do: <branch> is the integration branch, which ccwuji land moves; promote moves only protected branches`, and for the origin branch `nothing to do: <branch> is the origin branch, which ccwuji land publishes to; promote moves only protected branches`, since install refuses both names ("Protected branches" below); 3 refused, the word names no commit, as `ccwuji evidence list`'s, nothing moved; 3 NotForward (outcome `not-forward`): `<branch> is at <old>, which <commit> does not hold: a protected branch moves only forward`, nothing moved or pushed, owner whoever publishes this repository, next `promote a commit that holds <old>`, JSON `found` (<old>), `to`; 3 RemoteDiverged (outcome `remote-diverged`): `<remote>'s <branch> is at <found>, which neither holds <commit> nor is held by it`, nothing pushed or moved, same owner, next: decide which line stands (Wuji moves a protected branch only forward), then `ccwuji promote <branch> <commit>`, JSON `found`, `to`, `pushed` false; 3 PushRefused (outcome `refused`): `the remote <remote> refused the push of refs/heads/<branch>: <why>`, <why> being `its value was not the one leased`, `it is not a fast-forward`, `a hook on the remote declined it` or `git's summary was <summary>` (the words publish's PushRefused prints, cli publish_error_report.rs), then `<branch> was not moved here`, owner the remote <remote>, next `clear what the remote refused, then ccwuji promote <branch> <commit>`; 5 PushNotRecorded, as publish's, next `ccwuji promote <branch> <commit>`; 5 OpFailed, as join's (02): the op's ref was not at its expected value or the op was already done, nothing moved here, next `ccwuji promote <branch> <commit>`, which reads the values again; 2 no-guard-config or bad-config when guard.json is missing or bad (owner the harness that installs the guard, next `ccwuji guard install`), and usage (exit 2) for any other word |
| `ccwuji after-publish --move <zone>...` (no published zone: after a hotfix; ADR 0048) | land after_hotfix_pausing, then each named zone's folder brought to its branch tip, as after-publish brings it, and a zone left in place paused as after-publish pauses it. Before land's call, under `land`: a named zone whose own zone squash is on origin's line since the zone branch's merge base with origin (a commit carrying `Wuji-Zone: <zone>` and a `Wuji-Squash-Of` the zone branch holds, itself or as a recorded replay; a request squash, SPEC-land 13, is not one) is refused (ADR 0116) | as after-publish's; 3 SquashPublished, nothing moved and no zone replayed, one line per such zone `zone <zone>'s squash <commit> is on origin: --move replays only after a hotfix`, JSON `squash_published` [{zone, commit}], owner the caller, next `ccwuji after-publish <zone>` for each |
| `ccwuji guard install [--chain <hooks folder>] [--protect <branch>]... [--protect-none]` / `status` | land guard_install_chained (its chain, SPEC-land 06 "Chained hooks", ADR 0057; its protected branches, SPEC-land 06 "Protected branches", ADR 0103, below the table) / guard_status | 0 (status with no guard.json: not-installed; install over a bad guard.json rewrites it: installed); 3 on a foreign hook (next: move the repository's own hooks to their own folder, then `ccwuji guard install --chain <that folder>`), or a relative core.hooksPath (next: set core.hooksPath to an absolute folder, then `ccwuji guard install --chain <the old value>`), or a hooks folder shared with other repositories (outcome `shared-hooks-folder`, below the table, ADR 0086), or a chain that is the hooks folder itself; status: 2 bad-config when guard.json is not a Wuji guard config; status with both evidence lists empty also says "no evidence required by this repository's rule" (SPEC-land 10) |
| `ccwuji guard-hook <name>` | land read_guard_packs, then guard_decide_with_packs (SPEC-land 06; no evidence rule and no config.json, ADR 0160), input on stdin; with a chain, then the repository's own hook (SPEC-land 06 "Chained hooks") | 0 allow, silent: nothing on stdout or stderr, also with `--json`; 3 refuse, printing why, owner and next (git aborts); 2 no-guard-config or bad-config when guard.json is missing or bad (owner: the harness that installs the guard; next `ccwuji guard install`); 5 failure with its report |
| `ccwuji bisect <last pass> <failed> --timeout <s> -- <command>...` | land bisect | 0 with the culprit; a culprit landed on a resolution (land culprit_resolution for the culprit's commit, asked after bisect answers, SPEC-land 07) adds the line `it was landed on the resolution <commit>`, JSON `resolution` (null when none); culprit_resolution's error is answered as bisect's own BisectError::Git; 3 not found |
| `ccwuji backup` / `restore-backup <host>` | land backup / restore_backup | 0; backup's IntentOpen (an open land-backup intent with this run's key, so nothing was pushed): 3 refused, naming the op id, owner this repository's backup, next `ccwuji backup`, whose fresh run settles leftover intents first (SPEC-land 08) |

- **git failing inside the op log** (ADR 0189). In every report built by land_error_report or
  squash_error_report (land, squash with its `--fix`, `--without` and `--only` forms, withdraw with its `--only`
  form, backup, back-out, publish,
  would-merge, commit-files, after-publish), and in the reports of `ccwuji promote`, `snapshot`, `sweep` and
  `folders`, an OplogError::Git (exit 5), whether from a read, a check before the intent or the ref transaction,
  prints one report line `git failed inside the op log: <git's text>`, <git's text> being its GitError's Display
  (`git <args>: exit code <code>: <stderr>`, `no exit code` when there is none; a git stopped by a signal has
  stderr ending `git <args> was stopped by signal <n>`, SPEC-gitio), git's text as git wrote it: a stderr of
  several lines keeps its line breaks inside that one report line. It never says nothing moved, since the intent
  may stay open for recover. `ccwuji commit-files` in a zone folder, whose op runs after its commit is written and
  the folder's index set, adds the line `the commit <commit> was written and the folder's index set for the named
  paths` after it, as its other op-log failures do (cli #30033). The other arms of these reports print what they
  printed before.
- **A protected ref's refusal** (ADR 0059). In the same reports, an OplogError::Protected is exit 3, refused, one
  line `<ref> is protected by <by>: moving it from <current> to <new> is not a fast-forward, so nothing moved`
  (a delete: `deleting it is refused`; an absent ref: `from nothing`); owner whoever publishes this repository;
  next: find what moved `<ref>` (`ccwuji log`), then repeat. It is never the bare op-log line.
- **An attached checkout of the moved branch** (ADR 0157; SPEC-land 04 "An attached checkout of a branch that
  moves", 11, 14). `ccwuji publish` (with or without `--no-push`), `ccwuji publish-hotfix` and `ccwuji promote`
  answer CheckedOut with exit 3, outcome `checked-out`: one line per path, `<branch> is checked out at <path>, so
  moving it would leave that checkout's files behind the branch`, then `nothing was pushed or moved`; owner
  `whoever works in <path>`; next `git -C <path> switch --detach, then repeat the same command`. With two or more
  paths (as built, cli #26474): the owner is `whoever works in <path>` with each path joined by ` and `, and the next
  is one `git -C <path> switch --detach` per path, joined by `, `, then `, then repeat the same command`. JSON `branch`,
  `checked_out` [paths]; a publish refusal's JSON ends with `pushed` false. Wuji never moves that checkout's files.
- **A hooks folder shared with other repositories** (ADR 0086; SPEC-land 06). Bob: "(a) with an error message that
  helps the agent guide the user to wider use of ccwuji". `ccwuji guard install` given land's
  `HooksPathError::Shared { value, scope, origin, folder }` answers exit 3, outcome `shared-hooks-folder`, before
  any lock, with nothing written and no PATH warning, in words an agent can pass to its user as they stand:
  1. `core.hooksPath is "<value>", set in the <scope> git config (<origin>): every repository that uses that config
     shares the hooks folder <folder>`;
  2. `the guard's hooks there would run in each of those repositories, and in each one where Wuji is not set up git
     would refuse every ref update, every commit and even git init`;
  3. `nothing was written`;
  4. `to guard this repository alone, give it a hooks folder of its own; --chain <folder> keeps the shared folder's
     hooks running here after the guard allows a move`;
  5. `more: "Using Wuji across many repositories" in Wuji's README`.

  `<scope>` is git's own word (`system` or `global`). Owner `the <scope> git config (<origin>)`. Next
  `git config core.hooksPath <common dir>/hooks, then ccwuji guard install --actor <name> --chain <folder>`, the
  common dir and the folder each through the quoting rule (SPEC-cli 01): run in any of the repository's folders,
  `git config` writes the repository's own config, so the guard's hooks go into its own folder and the shared
  folder's hooks still run here through the chain. JSON fields: `hooks_path` (the value), `scope`, `origin`,
  `folder`, `own_folder` (`<common dir>/hooks`).
- **Protected branches** (ADR 0103; SPEC-land 06 "Protected branches", 14). `--protect <branch>` (repeatable)
  names a branch beyond the origin branch that only `ccwuji promote` moves; given, the names replace guard.json's
  list, in the order given, a name given twice kept once. Given neither flag, install keeps the list guard.json holds
  (none when guard.json is missing or bad), so a repeat install for a chain never drops a branch's protection.
  `--protect-none` empties it; given with `--protect`, both are refused, exit 2, naming both, as init's
  `--receipts-none` is. Each name is checked before anything is written: one that does not make a well-formed
  `refs/heads/<name>` (gitio check_ref_format) is usage, exit 2, `--protect "<name>" does not make a well-formed
  refs/heads/<name> ref name`; the origin branch is refused the same way, `<name> is the origin branch, which the
  guard holds already`, and the integration branch with its own line, `<name> is the integration branch, which the
  guard holds already`. The names are checked in the order given and the first bad one is the refusal, one line, as
  built. When git cannot run that check, exit 5, failed, `git could not check a --protect name: <git error>`, with
  nothing written. A listed branch need not exist: the first promote creates it. `ccwuji guard status` adds the line
  `protected branches: <a>, <b>` when the list is not empty, JSON `protected` [names], empty when none.
- **`ccwuji guard status` reports a shared hooks folder** (ADR 0094; SPEC-land 06 "guard_status runs the same
  check"). With `shared` set, the answer stays exit 0, since status reports and changes nothing. The outcome is
  `shared-hooks-folder`, and the lines are install's lines 1, 2 and 4, then:
  - with Wuji's hooks in that folder (either of the two read as Wuji's, as guard_status reads the hooks folder):
    `the guard's hooks are in that shared folder now`;
  - without them: `ccwuji guard install will refuse it until this repository has a hooks folder of its own`.
  The next is install's next. When Wuji's hooks are in the shared folder, it ends `, then delete the hooks
  whose last line is exec ccwuji guard-hook from <folder> once no other guarded repository uses it`. JSON adds
  `shared` {hooks_path, scope, origin, folder, own_folder}, null when not shared; `own_folder` is `<common
  dir>/hooks`.
  - Which answer wins: a foreign hook keeps its exit 3, outcome `foreign-hook`. Otherwise the shared answer
    replaces `installed` and `not-installed` and their lines; their JSON fields stay.
  - A relative core.hooksPath: status keeps its outcome and adds install's Relative lines; JSON `relative` is the
    value, null otherwise.

- **Evidence answers** (ADR 0044). Outcome words: `evidence add` recorded, already-recorded, differs, refused;
  `evidence list` listed, refused; land and publish no-evidence-rule, evidence-missing, origin-unevidenced.
  - NoRule: lines `no evidence rule is set`, then `nothing was landed` (or published); owner `whoever sets up Wuji
    in this repository`; next `set one with ccwuji init --require-land <name> --require-publish <name> --replace, or
    --require-none`.
  - EvidenceMissing: line `<commit> lacks the evidence <names>, so nothing was landed and integration was not moved`
    (publish: `nothing was pushed or moved`); owner `whoever proves and reviews <commit>`; next `record each with
    ccwuji evidence add <name> <commit> --actor <name>, then <the same verb>` (publish keeps
    `--no-push`); JSON `commit`, `missing` (the names).
  - OriginUnevidenced: lines `<remote>'s <branch> was moved to <found>, published without the evidence <names>` and
    `the local <branch> stays where it was and nothing was backed out, so the landing is still in flight`; owner
    `whoever pushed <found> to <remote>`; next records the names for `<found>` or asks that pusher, then
    `ccwuji publish` again; JSON `found`, `missing`. A publish refusal's JSON ends with `pushed` false.
  - `evidence add`: `recorded <ref>`; `already recorded: <ref> holds the same detail and file; nothing was
    written`; differs: `a different record stands at <ref>; nothing was written`, then the standing record (actor,
    time, detail, file) or why it cannot be read, owner its actor, next `a record is written once and never
    replaced: record under another name, or ask <actor>, who recorded the one that stands`. BadName and BadDetail:
    land's text, next naming the form (lowercase letters, digits and -, 1 to 40; a detail of one line). JSON `ref`,
    and `record` read back after the write (Differs: the standing record; null when none can be shown).
  - `evidence list`: `evidence for <commit>`, one line per record (`<name>: recorded by <actor> at <time>`, then
    `; <detail>` when it has one), one per unreadable record (`<name>: unreadable, so counted as missing: <why>`),
    or `no evidence is recorded for this commit`; then the rule's lines: `missing <name>, which <stage> checks`, each
    `land` name first, then each `publish` name not already listed (a name in both lists once, under land), next
    `record each missing name: ccwuji evidence add <name> <commit> --actor <name>`; or `nothing
    missing: every name the rule asks for is recorded`. JSON `records`: each readable record (an unreadable one is
    in `missing`, not here); `missing`: `[{name, stage}]`, `[]` with both lists empty, null with no rule.
  - An item with alternatives (SPEC-land 10 "The rule", ADR 0051). Wherever the lines above name a missing name
    (EvidenceMissing, OriginUnevidenced, `evidence list`), such an item reads `one of <a>, <b>`.
    A plain name reads as before. A line that lists several items (EvidenceMissing, OriginUnevidenced) separates them by `, `, or by `; ` when any of them has alternatives (SPEC-land 10 "The
    rule"): `<commit> lacks the evidence approval; one of ccjin-proven, g7-passed, so ...`. JSON keeps the item as
    written (`a|b`) in `missing` and in `name`. Items are compared as written, so an item in both lists is listed
    once, under land.
  - Its next. When any missing item has alternatives, next names the missing items as a list, in text as SPEC-land
    10 "The rule" says, in place of `each` or `them`, so an item's next records any one of its names. The rest of
    next is unchanged:
    - EvidenceMissing (publish-hotfix's too): `record one of <a>, <b> with ccwuji evidence add <name> <commit>
      --actor <name>, then <the same verb>`, or with two items `record approval; one of <a>, <b>
      with ...`.
    - OriginUnevidenced: `record <items> with ccwuji evidence add <name> <found> --actor <name>,
      or ask whoever pushed it, then <the same verb> again`.
    - `evidence list`: `record <items> with ccwuji evidence add <name> <commit> --actor <name>`.
    A list of plain names keeps `record each`, `record them` and `record each missing name`.
  - A word that names no commit (`evidence add` or `list`): exit 3, `"<word>" names no commit in this repository;
    nothing was read or recorded`. Usage (exit 2): a missing name or commit, an unknown option, a word after the
    commit, a flag with no value or given twice, an empty `--file`, `--file <path>` naming no file or one that
    cannot be read.
  - help: one landing row, `evidence add|list` (08).
- A change ID is resolved to a commit through `refs/wuji/squash/*` and `refs/wuji/request-squash/*/*` (ADR 0101);
  `ccwuji land` takes a commit id only,
  so an approval that names a commit lands that commit. Each `--with` value is resolved as would-merge's own
  squash is; the first refusal is the answer.
- `squash --fix` and `squash --without` (ADR 0050; SPEC-land 12):
  - Under `land`, then `join-<zone>`, since the zone may move; recover runs once both are held. A held lock is
    exit 4, as always.
  - Usage (exit 2): `--fix` with `--without`, `--fix` given twice, or `--fix` or `--without` with no request name;
    an empty or blank name is no name (`needs a request name`). `--without` may be given more than once, one
    request each. The word after either flag is taken as given, as `--message`'s text is; a word that names no
    joined request is NotJoined (exit 3).
  - squash keeps one usage line: `ccwuji squash <zone> [--fix <request> | --without <request>... | --only
    <request>] [--message <text>] --actor <name> [--key <operation key>] [--json]`.
  - No folder is moved. The zone's folder needs no move: the zone's new tip has the old tip's tree, so a move would
    change none of its files or its index. Request folders are replayed at their next join.
  - No evidence carries to the new squash commit (SPEC-land 12). The harness reads `ccwuji rereview <reviewed>
    <new>` and records what it decides with `ccwuji evidence add`.
- `squash --only` and `withdraw --only` (ADR 0101; SPEC-land 13):
  - Under `land`, then `join-<zone>`, as every squash; recover runs once both are held. No ref of the zone moves
    and no folder is moved.
  - Usage (exit 2), as built: `--only and --fix are given together`, `--only and --without are given together`,
    `--only is given twice`, and `needs a request name` for `--only` with no name or an empty or blank one.
    withdraw takes `--only` and no other flag but the shell's; its usage line is `ccwuji withdraw <zone> [--only
    <request>] --actor <name> [--key <operation key>] [--json]` (as built).
  - cli reads the request's folder record (folders) for its branch and base before calling land, as join does
    (03). A request whose folder is gone still has its record and branch, so it squashes as one that is present.
  - A paused zone (below) refuses `squash --only` as it refuses its squash, with the same line and next.
  - The squash is a squash like any other to the other verbs, and each takes it as it takes any squash today:
    `ccwuji land` and `ccwuji rereview` take its commit id; `ccwuji would-merge` and `ccwuji evidence add` take its
    commit or its change ID, through the lookup above.
- Zone folders and after-publish: after land's after_publish answers, for every zone the command
  names whose zone folder exists, whatever land answered for it, the folder moves to the zone branch's tip. It moves
  from <old>: the newest value zone/<z> has held whose tree equals the folder's index tree (gitio index_tree). The
  values are the tip now, then the old and new of every op in the op log that moved refs/heads/zone/<z>. The move is
  gitio folder_move_with_receipts(<old>, tip) with the config's receipts (01). There is no saved check: a zone folder has no saved state. An index already
  at the tip's tree is left as it is. A folder is refused, nothing in it changed and the other zones still done, in
  two cases:
  - No value matches (staged changes, or an index nowhere the branch has been). The refusal says the index matches
    no commit of the zone branch. Its next, in words: take the staged changes out of the folder without resetting its
    index to HEAD alone, then repeat.
  - Unmerged entries, or an unstaged edit or untracked file in the way. The refusal lists the paths. Its next, in
    words: move each one out of the folder or put it back to the folder's index copy, leave the index as it is, then
    repeat.

  A refused folder makes the command exit 3, naming the folder. The repeat is `ccwuji after-publish` with the same
  zones, and it finishes: it finds the folder wherever the branch has stood.
- After-publish holds `land` across the command and takes one `join-<z>` at a time in command-line order.
  It waits up to `join_wait_seconds` separately for each zone, printing one line on stderr when it starts
  waiting, with the lock name, pid, host, operation key and time. Under each join lock it runs recovery,
  reads the zone's current requests and pause, processes the branch, folder and replay pause, and releases
  the lock before starting the next zone. A zone still busy at its deadline is left out (a published zone: its land call is not made) and its folder
  untouched: one line `zone <z> not moved: join-<z> is held by <holder> since <time>`, next the repeat. The other
  zones go on, and the command exits 3 for it, as for a refused folder, never 4: the publish has happened.
- **A zone left in place pauses in its zone folder** (ADR 0079). after-publish and after-hotfix call land's
  `_pausing` twins (SPEC-land 05).
  - For each zone left in place whose zone folder stands at the zone's tip after the folder move above (its index
    tree the tip's, not on a partner merge), the cli writes its pause there (land pause_zone_replay), under the
    `join-<z>` it holds. It prints `zone <z> left in place: its replay onto origin conflicted at <commit>; paused in
    <folder>`, then the files, next `cd <folder>, then ccwuji resolve --actor <name>` (01), owner the zone's
    coordinator.
  - A pause write that fails (pause_zone_replay's error; as built): the zone's lines as before, then `zone <z> not
    paused: <why>`. The exit is 5, outcome `pause-failed` (a failed folder's `folder-failed` comes first), owner the
    zone's coordinator, next `fix why zone <z> was not paused, then ccwuji after-publish --move <z>`.
  - A zone with no zone folder, or one not at the tip: listed with its files as before. Its next is `ccwuji folder
    zone <z> <path>` or `ccwuji folder refresh <folder>`, then `ccwuji after-publish --move <z>`.
  - A zone left in place is no refusal: the exit stays 0 for both. JSON `paused` lists [{zone, folder, commit}].
  - **A paused zone** (its zone folder holds `wuji-zone-replay.json`) is left out of the land call, and its folder is
    untouched. It gets one line, `zone <z> is paused in <folder>: ccwuji resolve there first`, JSON `paused`, exit 0.
    So does `--move <z>` on it.
  - While a zone is paused, every verb whose op would move `zone/<z>` refuses, exit 3, nothing changed, next
    `cd <folder>, then ccwuji resolve --actor <name>` (01); join's next adds `, then cd <request folder>, then
    ccwuji join` (03). That covers join into it (03), commit-files in its folder, its squash, `squash --fix` and `squash --only`, and
    undo or restore of a zone op. Only resolve in its folder moves it (03). Each verb checks while it
    holds `join-<z>`, taken after `land` where the verb takes `land`, as `squash --fix` takes them. So a plain
    `ccwuji squash` takes `join-<z>` after `land` too (as built).
  - The refusal (as built): outcome `zone-paused`, the line `zone <z> is paused in <folder>: after-publish left its
    replay onto origin conflicted`, then the verb's own `nothing was ...` line (`nothing was joined`, `nothing was
    squashed`, `nothing was undone`, `nothing was restored`), owner the zone's coordinator, JSON `paused_folder`.
    restore refuses a `refs/heads/zone/<z>` of a paused zone before it moves any ref or folder.
- A zone folder on a partner merge (its record's `merge`, SPEC-folders WO-folders-9; ADR 0047) is left where it
  is: one line `left <path>: on a partner merge for a run; ccwuji folder refresh brings it to the tip`, JSON
  `on_merge` [path]. It is no refusal and does not change the exit code: its plain refresh brings it to the new tip.
- A folder git lists that is gone, or goes while the command reads it (a request folder removed after its join),
  is skipped: it is not an error, and the other folders and zones go on (SPEC-folders WO-folders-8: a verb skips a
  folder that is not present). after-publish never drops its registration; that is sweep's, on evidence (ADR 0057).
- **Zone folders follow their branch** (ADR 0057). Every verb whose op moves `refs/heads/zone/<z>` then brings
  the folder checked out on that branch (the worktree git lists with that branch; none, or a gone one: nothing to
  do) to the new tip by after-publish's move above, under the `join-<z>` it holds for the move: join's
  fast-forward of the zone (03), after-publish and after-hotfix (above), and undo or restore of an op that moved a
  zone branch. squash
  needs none (its new tip has the old tree, above), nor does commit-files (it commits from that folder). A refused
  move is after-publish's two refusals: the ref move stands and nothing in the folder changes. after-publish exits
  3 for it as above; every other verb keeps its own answer and exit and adds one line, `zone folder <path> not
  moved: <why>`, owner the zone's coordinator, with the refusal's next. The next refresh, after-publish or
  zone-moving verb finishes it, from wherever the branch has stood.
- A stopped integration folder move is finished by the next land, back-out or publish. Each, under the
  land lock and before its own land call, finds the integration folder; when its index tree equals the tree of the
  old value of the last op that moved the integration branch (the move it missed, read from the op log)
  and the branch is now elsewhere, it moves the folder from that old value to the branch tip, then goes on. An
  index anywhere else is not a stall: the verb goes on and the folder is not touched. So a repeat after a kill
  finishes the move, even when land's own answer is the repeat one (NothingToPublish, NothingToBackOut, Landed).
  When that finish is refused (local changes in the way in the integration folder), the verb stops there: exit 3,
  its own land call not made, integration not moved, nothing changed; the refusal names the folder and lists the
  paths in the way. Its next, in words: move each listed path out of the folder or put it back to the folder's
  index copy, leave the index as it is, then repeat the verb. Known limit: a clear that resets
  the index to HEAD (already the branch's new commit) leaves no stall for the repeat; the folder's files are then
  its owner's to bring to HEAD, unreported.
- `ccwuji guard-hook` reads only guard.json, the moves of WUJI_OP's open intent (oplog open_intent) and land's
  read_guard_packs, as row 28 says. It reads no config.json (ADR 0160). It takes no lock and moves nothing. Git runs it with git's
  own arguments (SPEC-land 06-guard.md; the hook script execs `ccwuji guard-hook <name>`), so it takes no
  `--actor` and records no op: it acts as git.

- Hooks: `ccwuji squash` and `ccwuji commit-files` (zone and integration folders) run pre-commit and
  commit-msg (SPEC-gitio "Commit hooks"); refused: exit 3, nothing moved, the hook's output shown (01 "Output"). One
  refusing-hook test per verb per hook.

## Tests
RIT (Nagatha, cli_rit): the Done-1 flow end to end through these verbs and the agent verbs, on two zones with a bare
remote.
