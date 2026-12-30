# WO-cli-1: the shell

## Arguments
- `ccwuji <verb> [args] [--json] [--key <operation key>] [--actor <name>]`. std only; no argument library.
- Names (ADR 0027): the command is `ccwuji`, one binary with one name. The build makes no
  second name. Every text printed for a person or agent (usage, `next:`, refusals, report lines) names
  `ccwuji <verb>`, and the scripts Wuji writes for git to run call it by the same name (the guard hooks'
  `exec ccwuji guard-hook <name>`). `ccwuji guard install`, when the first `ccwuji` on PATH is not Wuji, says so
  (exit 0, installed): the hooks would run that program. It is Wuji when its canonical path is this binary's, or else
  its bytes contain Wuji's marker, a fixed byte string every Wuji binary carries (NUL,
  `wuji-binary-marker/5e3a9d7c1e4b9a`, NUL; ADR 0028); the candidate is read, never run.
  No `ccwuji` on PATH: the same, it says no `ccwuji` is on PATH (exit 0, installed). Either way its `next:`
  is to put this binary on PATH as `ccwuji`. A PATH with no git on an absolute entry, an unset or empty PATH
  included, never reaches this check: the git floor refuses first (Folder context; ADR 0016). In a repository Wuji's
  own names are `wuji`: a file (wuji-join.json), a ref (refs/wuji/*), a directory (`<common>/wuji/`), the trailers
  (`Wuji-Change-Id`, `Wuji-Request`, `Wuji-Zone`, `Wuji-Squash-Of`) and the hook variable (`WUJI_OP`).
- Names from before the rename (`mr`, `mortar`; ADR 0027): a repository Wuji used under them is moved to the new names
  the first time any verb opens it (SPEC-oplog "The rename's move"). A commit made before the rename keeps its
  `Mortar-*` trailers; every reader of a trailer takes `Mortar-<name>` as the old spelling of `Wuji-<name>`, and a
  message that has both is read by its `Wuji-` one. A path whose attribute is `merge=mortar-regenerate`, written by a
  user in `.gitattributes`, is read as `wuji-regenerate` (SPEC-join). Nothing Wuji adds uses an old name; a replay
  copies a message as it is, old trailers included (SPEC-join WO-join-1).
- Unknown verb or bad arguments: exit 2, with the verbs listed.
- Help: `ccwuji help [<verb>]`, `--help` and `-h` are answered before anything else and change nothing (08-help.md).

## Config
- `<git-common-dir>/wuji/config.json`, read with oplog's JSON reader, written by `ccwuji init`, and by `ccwuji zone
  set`, which rewrites one zone's paths and, when asked, the root files, keeping every other key (05, ADR 0115):
  {origin_branch, integration_branch, remote, zones: {<zone>: {paths: [...]}}, root_files: [...],
   build_dirs: [...], cap_bytes, floor_bytes, formatter: {command: [...], timeout_seconds} | null,
   evidence (kept as read, ignored), save_refuse: [<pattern>...], receipts: [<pattern>...], merge: {union_tables: {<file>: <table>}}, join_wait_seconds,
   checkpoint_remote} (save_refuse: ADR 0031; evidence: ADR 0191; receipts: ADR 0057; checkpoint_remote: ADR 0128).
- `join_wait_seconds` is optional. A nonnegative integer sets the wait for each zone's join lock in seconds.
  The default is 600. Zero gives one attempt. `init` preserves the setting, including with `--replace`.
- `evidence` is no longer Wuji's (SPEC-land 10, ADR 0191). The reader accepts the key with any value and ignores it,
  and a rewrite keeps it exactly as read. init writes none, and its `--require-land`, `--require-publish`,
  `--require-hotfix` and `--require-none` options are gone: each is an unknown option, exit 2.
- `save_refuse` is the save rule of 02 (`ccwuji save`): path patterns, each matched against the whole path from the
  folder's top (ADR 0034). Each is git's wildmatch with WM_PATHNAME: `*` and `?` never
  cross `/`; a leading `**/` matches zero or more folders, so `**/.env` matches a root `.env`; a trailing `/**`
  matches everything inside; `/**/` matches zero or more folders. So only `**` crosses `/` (a leading `**/`, a
  `/**/` or a trailing `/**`): `*.pem` refuses a top-level `k.pem` but not `src/k.pem`, which `**/*.pem` refuses.
  This is not `.gitignore`'s reading, where a pattern with no `/` matches at any depth. A leading `!` negates. The
  list is read in order and the last pattern that matches decides: a path is refused when that pattern is not
  negated.
  Unset, it is the default list in 02; `--save-refuse <pattern>` (repeatable, in order) replaces that list, and
  `--save-refuse-none` empties it (refused with `--save-refuse`, exit 2, naming both).
- `receipts` (ADR 0057) names files a tool rewrites and proves again after every move, such as check receipts:
  path patterns read as `save_refuse`'s are. A conflict on a path they match settles to the onto side in every
  merge Wuji makes (SPEC-join WO-join-1 "Receipts"). Every folder move a verb makes passes the same matcher, so an
  untracked file in the way on a path they match is overwritten by the incoming version (SPEC-gitio "An untracked
  receipt in the way is overwritten", ADR 0089). That covers save, join, resolve, release, keep, restore, undo,
  the zone folder's move and the integration folder's move, each through folders move_folder_with_receipts or gitio
  folder_move_with_receipts; the forms without receipts go once no caller is left.
  Unset, or set empty, no path settles and no untracked file is overwritten. `--receipts <pattern>`
  (repeatable, in order) sets it; a repeat of init without it leaves the list as it is. `--receipts-none` empties
  it (refused with `--receipts`, exit 2, naming both, as `--save-refuse-none` is). The key is written only when
  set, and an absent key reads as unset.
- `merge.union_tables` maps exact repository-relative paths to top-level TOML array names. For example, add
  `"merge":{"union_tables":{"jin.toml":"check"}}` to the JSON config. Init preserves the map, including on
  `--replace`. An optional TOML file accepts the same rules (ADR 0192). Its home is
  `<git-common-dir>/.code-chi/wuji.toml`, read with ccutillib's config-file reader; the file Wuji read before,
  `<git-common-dir>/wuji/config.toml`, is still read.

  ```toml
  [merge]
  union_tables = { "jin.toml" = "check" }
  ```

  - The TOML file holds only `[merge] union_tables`. No JSON key is read from it or copied into it, and the JSON
    config is read and written as above.
  - With one of the two TOML files present, it is the TOML map. With both, equal maps are read once as the TOML
    map; maps that differ are a configuration error naming both files. Reading never writes either file.
  - `ccwuji config-relocate`, in a repository folder, copies `wuji/config.toml` byte for byte to
    `.code-chi/wuji.toml` and is the only way the file moves. With no `wuji/config.toml` it says there is nothing
    to relocate, exit 0. With no `.code-chi/wuji.toml` it copies, names the new path, exit 0. With an equal map
    there it says the file is already relocated and changes nothing, exit 0. With both files present, both are
    parsed: a malformed one is exit 2, outcome `bad-config`, naming it; two valid maps that differ are exit 2,
    outcome `refused`, naming both files; either way nothing is written. It never edits or removes `wuji/config.toml`. It stands
    alone: it reads no JSON config, takes no `--actor`, runs no store migration and needs no init, so it works in
    any Git repository, an uninitialized one included. Uninit deletes `.code-chi/wuji.toml` (09). Its outcomes are
    `relocated`, `nothing`, `already-relocated`, `refused`, `bad-config` and, when git or the disk fails, `failed`
    (exit 5, as "Exit codes" says), with no target file left half written. Into an absent target the bytes are
    copied as they are, not validated first; a read validates them, as for either file.

  The JSON map and the TOML map may name different files. A duplicate path, an empty table name or an invalid relative path
  is a configuration error. With neither map, Git's file merge stands. Receipt patterns take precedence.
  The rules apply to conflicts in every tree merge, including partner cuts and refreshes, join and resolve
  replays, after-publish moves, squashes, would-merge and landing. See SPEC-gitio for order and refusals.
- `moot` (ADR 0087) turns the MOOT-aware mode on for this repository ("The MOOT-aware mode", below). `--moot` writes
  `moot: true` and `--moot-off` writes `moot: false`; given together they are refused, exit 2, naming both; a repeat
  of init with neither leaves the key as it is. The key is written only when set, and an absent key reads as false.
  So `--moot-off` over a config with no `moot` key is not a different value: it writes `moot: false` with no
  `--replace` and answers exit 0, outcome `written`, init's word for a write. `--moot` over `moot: false`, or `--moot-off` over
  `moot: true`, is a different value, refused unless `--replace`, as every other key is.
- `checkpoint_remote` (ADR 0128) names the git remote `ccwuji save-push` puts request branches on (02). It is
  separate from `remote`, which publish uses and which may be a local origin. It is optional and written only when
  set. Unset, save-push is refused before anything runs (02), and no other verb reads it.
  - `ccwuji init ... --checkpoint-remote <name>` writes it. A missing or empty value, or one starting with `-`, is a usage error, exit 2, with nothing
    written.
  - Over a config with no `checkpoint_remote` it is written with no `--replace`, as `--moot-off` over no `moot` key
    is, and answers exit 0, outcome `written`. A different name over a set one is refused unless `--replace`, as
    every other key is. A repeat of init without the flag leaves the key as it is.
  - A config file holding a value init would refuse (empty, or starting with `-`) cannot be read: exit 2,
    bad-config, naming the file (below), for every verb that reads the config.
  - Wuji does not check that git knows the name. A name git does not know is save-push's Unreachable answer (02).
- `ccwuji init --origin <branch> --integration <branch> --remote <name> ...`: writes it; repeat with the same
  values changes nothing; different values are refused unless `--replace`. Missing config: every other verb
  refuses with next step `ccwuji init`.
- **Who commits** (ADR 0108). Wuji commits as git would, with the identity these four give:
  - the author: `GIT_AUTHOR_NAME` and `GIT_AUTHOR_EMAIL`, each read first from the environment and then from git
    config's `user.name` and `user.email`;
  - the committer: `GIT_COMMITTER_NAME` and `GIT_COMMITTER_EMAIL`, read the same way.

  A value that is unset or empty counts as missing. Only those four variables reach git (SPEC-gitio, "Who
  commits"). Dates, and every other `GIT_*` variable, do not.
- **init checks the identity before anything is written**, on every call, a repeat included.
  - **How.** The environment is read by cli. `user.name` and `user.email` are read through gitio's
    `config_setting` in the repository, so a repository's own value counts over a global one, as git's does.
  - **When any of the four is missing,** init refuses: exit 3, outcome `refused`, nothing written.
    - One line per missing item: `no author name: set GIT_AUTHOR_NAME, or git config --global user.name "<name>"`.
      The other three are worded the same, with GIT_AUTHOR_EMAIL and user.email, GIT_COMMITTER_NAME and user.name,
      GIT_COMMITTER_EMAIL and user.email.
    - next: `set them, then ccwuji init again`.
    - JSON `identity_missing`: the missing variables' names, in that order.
  - **A git failure reading the config** is exit 5, as any git failure is.
  - **Until the pass-through ships**, the four variables do not count. They count once gitio's pin is a ccvcslib
    that passes them to git (SPEC-gitio, "Who commits"). Until then init checks `user.name` and `user.email` alone,
    and its lines name only `git config --global`. So init never accepts an identity a save would then lose.
  - ZUT: the decision over the four values and the config's two, each missing in turn, and an empty value.
  - ZIT: a throwaway repository whose config sets neither, run with the four unset, refused with nothing written.
- init reads core.hooksPath's scope as `ccwuji guard install` does (SPEC-land 06, ADR 0094). When install would
  refuse it as Shared, init still writes the config and exits 0, but adds one line before its next:
  `core.hooksPath is set in the <scope> git config (<origin>), shared with other repositories: ccwuji guard
  install will refuse it; ccwuji guard status says how to give this repository its own`. JSON `shared_hooks`
  {hooks_path, scope, origin}, null otherwise. init's next is unchanged. A relative value adds no line (install
  refuses it in its own words), and a git failure reading the scope adds no line either: init still exits 0, since
  the line only warns.
- init's other flags mirror the config keys: repeatable `--zone <zone>=[<path>[,<path>...]]`, `--root-file`,
  `--build-dir`, `--formatter <word>`, `--cap-bytes`, `--floor-bytes`, `--formatter-timeout`. An unset value
  takes folders' or snapshot's default.
- `--zone <zone>=`, with nothing after `=`, gives the zone no paths (`paths: []`; SPEC-folders WO-folders-1, "A zone
  may have no paths"; ADR 0054). An empty path among others (`a,,b`, `a,`) is still refused. A path `.` is the whole
  tree (SPEC-folders WO-folders-1), so `--zone orc=.` gives the orc zone a whole folder. init's usage line shows the
  form above. ZUT: `app=` gives `[]`, and `app=a,` is refused.
- A config that cannot be read is refused even with `--replace` (exit 2, bad-config), naming the file; next step: mend or
  remove it by hand.
- LandRefs and the protected list are built from it for every call. The protected list (SPEC-oplog: never moved
  backward, by undo and restore included) is the origin branch and each branch guard.json's `protected` names
  (SPEC-land 06, ADR 0103); with no guard.json, or one that cannot be read, it is the origin branch alone. Each
  entry's `by` (OplogError::Protected's, shown in the refusal) is `Wuji config origin_branch` for the origin branch
  and `Wuji guard.json protected` for a listed one. This list is the op log's; `ccwuji promote` passes land's
  promote guard.json's names alone (SPEC-land 14), so a promote of the origin or integration branch is NotProtected.

## Folder context
- The git floor: once per run, before any verb that runs git, the version is checked against
  gitio's floor (2.46.0); under it, exit 3 naming the git found and the floor; next: install git 2.46 or newer,
  then run `ccwuji <verb>` again. Exempt: help, `--version`, install, uninstall and `ccwuji guard-hook`.
- A git that could not be run is refused by the same check, exit 3. Wuji runs only the first `git` file on an
  absolute entry of PATH (SPEC-gitio), so an unset or empty PATH, or one whose only git is reached through a
  relative or empty entry, has none. gitio gives every such case one answer ("git could not be run"): no git file
  there, one that did not start, or one that did not answer in time. The text says git could not be run, and that
  Wuji runs only the first `git` on an absolute PATH entry: none was there, or it did not start or did not answer
  in time. next: put a working git 2.46 or newer first among PATH's absolute entries, then run `ccwuji <verb>` again
  (ADR 0016, ADR 0017). When gitio gives a reason (`GitError::unavailable_reason()`, SPEC-gitio "Why git could not
  be run", ADR 0095: a git found that would not start), the line ends "; the cause: <reason>", for example `; the
  cause: git could not be started: /usr/bin/git in /work/repo: Resource temporarily unavailable (os error 35)
  (tried 3 times)`. So a refused start (too many processes or open files, a folder git may not enter) is told
  from a missing git. cli asks gitio for the reason and never reads the text. The next step is unchanged.
- A git killed by a signal from outside while the check runs (gitio's failed GitError with no exit code, its stderr
  ending `git <args> was stopped by signal <n>`, ADR 0082) is a floor refusal too, exit 3. The check asks gitio's
  `GitError::is_killed_by_signal()` (SPEC-gitio), as it asks `is_unavailable()` above, and never reads the text
  itself (ADR 0081). The args are those
  ccvcslib ran, its own `-c` settings included, so the line reads `git -c diff.autoRefreshIndex=false version was
  stopped by signal 9`. The refusal prints
  gitio's stderr as its one line, names this machine's git as the owner, and gives next: install a working git 2.46
  or newer first among PATH's absolute entries, then run `ccwuji <verb>` again. The cause is the machine's git, not
  Wuji's state.
- In every floor refusal `ccwuji <verb>` names the command that was run, its subcommand included when the verb has
  them (`folder`, `guard`): `ccwuji guard install`, `ccwuji folder request`. `ccwuji guard` alone is not a step anyone
  can run (ADR 0017). So the floor never meets a `folder` or `guard` with no subcommand, or with a word that is not
  one of its subcommands: that names no verb that runs git, so it is a usage error answered before the floor (exit 2
  with that verb's usage forms), whatever git is on PATH (ADR 0019).
- The agent verbs are status, save, save-push (ADR 0128), need, join, resolve, undo and absorb (ADR 0049), 08's
  first group. Help and the skill call them the folder verbs (ADR 0166); this spec keeps "agent verbs" as their
  name. They run in a request folder or a checkout (SPEC-checkouts); a checkout's actor is its branch name.
- Agent verbs take no folder, zone or request argument: the folder is the worktree holding the current directory
  (gitio toplevel), its record read through folders. Not in a Wuji folder: refused, saying so. `ccwuji join --with`
  names the join's partners, never its own folder, zone or request (03; ADR 0047).
- Actor: for agent verbs, `<zone>/<request>` from the record; for other verbs `--actor`, required, except
  `ccwuji guard-hook`: git runs it with git's own arguments, it moves nothing and records no op, so it takes no
  `--actor` (WO-cli-6). `--actor` on an agent verb is exit 2. An agent verb run in a zone folder is refused (exit 3),
  naming the folder's kind, except status and resolve, which serve a zone replay paused there (02, 03; ADR 0079).
  A zone folder names no request to act as, so resolve there takes `--actor`, required as on a harness verb; status
  there records no op and takes none (exit 2, as on any agent verb).
  `ccwuji log` and `ccwuji stats` are also excepted: they only read and record no op, so they take no actor of their
  own (log takes `--actor` as a filter; WO-cli-5). The rename's refs op, run before every verb that reads the
  store, records the actor `ccwuji` whatever the verb (SPEC-oplog, "The rename's move", step 3).
- Every verb that moves a ref: take the lock it needs (`join-<zone>`, `land`, `folders` or a folder's
  `folder-<id>`, SPEC-folders "Two locks") through oplog with_lock, run recover, then act. A held lock: exit 4,
  naming the holder and since when (after the wait for `join-<zone>`, `folders` and `folder-<id>`, SPEC-oplog
  WO-oplog-3). After-publish handles a join timeout per zone (06).
  A command waiting for a lock (`join-<zone>`, `folders` or a `folder-<id>`) names that lock and its holder once on
  stderr, when it starts to wait for a known holder, including with `--json` (Orc #18117: a silent 120 s wait on
  `folders` read as a hang). A wait of 0 is one attempt and no wait, so it prints no such line; its exit 4 names the
  holder as above. The log's own lock `oplog` (ADR 0055), which every verb that writes the log takes last,
  is the same: held past its short wait, exit 4 in every verb, naming the holder and since when.
  - **A bad lock name** (ADR 0109).
    - A BadName from cli's own lock call is a zone's: exit 3, outcome `refused`, the line `the zone "<zone>"
      cannot name a lock file; nothing ran`, owner `the zones in the Wuji config`, as before.
    - A BadName that comes back inside a FolderError is the folder lock's. folders makes every folder id within
      oplog's rule (SPEC-folders "Two locks": the admin name, else `x-` and its digest), so this one is Wuji's own
      fault, never the user's: exit 5, failure, the line `the folder id "<id>" cannot name a lock file: folders makes
      every id within the rule, so this is a Wuji fault; nothing ran`, next `report this line; nothing changed`.
    - A verb that reports several checkout failures at once (`folder attempts`, AttemptsStopped) exits 5 when any of
      them is this BadName: a Wuji fault outranks a refusal. Every failure is still listed.
    - A verb whose earlier steps already changed something before the BadName came back reports those first, and
      its next is `report this line` alone. That covers `folder attempts` when AttemptsStopped's `made` is above 0
      (SPEC-folders make_attempts), 05's set-aside verbs ("nothing set aside") and uninit,
      whose guard step has already removed the hooks. uninit says so with `removed the guard's <n> hooks; nothing else
      changed`, the line 09 gives for an unreachable folder.
  - **A folder removed meanwhile** (FolderError::RemovedMeanwhile, SPEC-folders "Two locks", ADR 0109): exit 3,
    outcome `folder-gone` (ADR 0179), the line `<folder>: the folder was removed before this run's checkout; nothing
    changed`, next `nothing to do: the folder is gone; ccwuji disk lists the folders that stand`. The line is printed
    as it is, inside no verb's own wrapper. A verb whose earlier ops already moved refs (restore) reports those
    first, as below, and the line's "nothing changed" speaks of that folder alone. JSON adds `folder`, the path, as
    the other `folder-gone` answers do (Coord-cli #28533).
  - **A folder that is not there** (ADR 0179). A GitError for which gitio's `is_no_folder()` names the verb's own
    folder is answered exit 3, outcome `folder-gone`, earlier moves reported first. The verb's own folder is an agent
    verb's folder context, status included, which takes no lock, or the folder a harness verb was given or acts on:
    `folder restart <zone>`'s zone folder, the standing folder it moves, is its own (Coord-cli #28537). A folder verb
    run with a folder path (folder release, widen, narrow, refresh and remove) has the folder it was given as its
    own, never the working folder it runs from: folder-gone names the given folder, and a gone working folder beside
    a standing given folder is not folder-gone but the repository read's own failure, as any other folder's (cli
    #28745, ozqyyloz#3). folder keep, drop and attempts take no folder path: their own folder is the folder context,
    the working folder, so a gone working folder is folder-gone naming it (cli #28952). Two edges follow from this (cli
    #29105). A gone working folder with the given folder also absent is the repository read's own failure naming
    the working folder: that read fails first, and its error names no folder of the verb's own. folder release,
    widen or narrow that fails before it has a readable folder path takes the folder context's rule: the agent
    words outside a repository (below), and folder-gone naming the working folder when that is gone. The answer holds as well when a verb's read of its own folder's record or base fails because that folder is not there:
    every such read, a checkout's through read_base_of and a request's through read_request_base (join, resolve,
    status, folder release), by every caller (Coord-cli #28549): verbs asks the FileSystem whether the folder
    stands before it answers the read as a plain failure, and a folder that does not stand is this answer. The answer
    holds wherever the error comes back: the shell's read of the folder context (verbs' ContextError::Git, before
    any verb runs) as well as a verb's own later git call. The line is `no folder at <folder>; nothing changed`,
    true whether the folder was removed or never made. When an earlier step of the verb already moved something (a
    refresh after set_zone_merge, save's move after rewrite_base, a snapshot ref moved before the folder went), its
    lines come first and the line reads `no folder at <folder>; nothing else changed` (cli #28033). An op the verb
    opened and closed failed when its folder went (folder restart's, folders ozqyyloz#6) moved nothing: an op record
    is not a move, and the line stays `nothing changed` (Orc #28739). The owner is `whoever gave the folder`, and the next is
    `nothing to do here: there is no folder at <folder>; ccwuji disk lists the folders that stand`, never a repeat.
    JSON adds `folder`, the path. `folder-gone` is the one stable field for a verb's own folder being gone: a caller reads it
    and never the line's words. A no-folder refusal for any other folder stays the GitError it is.
  When a later op of a verb that runs several (join, save, land) meets a held lock, the
  verb first reports what its earlier ops already moved, as its other late refusals do; "nothing moved" is said
  only of the refused op.
  In every verb's held-lock report, the lines about the lock's takeover guard (SPEC-oplog WO-oplog-3 and 5) come
  before the held line, so the report ends on the held line and the verb's own last words.

## Output
- Plain text: what happened, then where things stand; the last line is always `next: <one step>`.
- A next that names a verb requiring `--actor` (Folder context, "Actor") prints it with `--actor <name>`, for the
  reader to fill in, so the step runs as written (as built). This spec writes such nexts without it, as `ccwuji
  folder remove <path> --drop` (05), and the printed next adds it.
- **A step that runs in another folder is reached by `cd`** (ADR 0085). An agent verb takes no folder argument
  (Folder context), so a next never passes it one: a step that must run in a folder other than the one the reader
  stands in is written `cd <folder>, then <step>`, as `cd <folder>, then ccwuji resolve --actor <name>` for a zone
  paused in its folder (03, 04, 06). The folder is a word of that `cd`, quoted as the next point says. A step that
  names its place in words and prints no path, as `ccwuji join in the request's folder`, stays prose.
- **A word a next fills in is quoted when it needs it** (ADR 0081), so a pasted next runs as written whatever the
  path. That is every path, ref, id or name a printed next puts in a command, each path of a `<paths>` list a word of
  its own. A
  word made only of ASCII letters and digits and `- _ . / , : @ = + %` prints as it is, so every next that prints
  today keeps its bytes. Any other word, the empty one included, is printed in single quotes; an embedded single
  quote is written `'\''` (close, escaped quote, reopen), as a POSIX shell reads it. On Windows the same rule holds,
  but an embedded single quote is doubled (`''`), as PowerShell reads it (SPEC-platforms, On Windows 12). A Windows
  path holds a backslash, so it is always quoted, and both shells read a backslash inside single quotes as itself.
  One rule serves every next, through one helper. Only the printed `next:` quotes: its words stay raw in `--json`,
  and the report's other lines name paths as they are. However the helper marks the words it fills in, no
  character of that marking reaches the output, a malformed mark included (as built, Orc #25211). A path that
  itself holds such a character prints it as the path's own, quoted by this rule.
- `--json`: one object {verb, ok, outcome, next, ...} with full commit ids and change IDs; nothing else on stdout.
- A refusal says why, who owns the thing, and what to do (`next:`), in both forms.
- **The owner a refusal names** (as built in cli 0.9.4, and ADR 0091 for an own folder):
  - `this request`: a refusal about the request's own work or record, such as absorb's, join resolve's, and a
    request not joined.
  - `this request's folder`: a move refused because files in the folder are in the way (join's, resolve's and
    keep's MoveRefused). The fix is in the folder's files, so the folder is named.
  - For the folders refusals: `the zone's coordinator` for a missing zone branch or a zone's standing folder;
    `whoever runs this machine` for disk under the floor; `the agent working in <path>` for a branch checked out
    in another folder; none for every other variant. NotAFolder is below.
- **A folder that is not a Wuji folder** (ADR 0091). NotAFolder means the path has no worktree, no Wuji record or
  no branch, or its HEAD is on another branch. What the refusal says depends on whose folder it is:
  - **The verb's own folder.** That is the request or attempt folder an agent verb runs in, the folder a folder
    verb acts on (remove, keep, drop, release), or a folder join, resolve or undo moves. The why is `<path> is not
    a Wuji folder: <reason>`, the owner is `this request`, and the next is `ask the zone coordinator for a new
    request folder`. No ccwuji verb can act on a folder with no Wuji record. `ccwuji folder remove --drop` meets
    the same refusal, so a next that names it would send the reader back to the same refusal.
  - **A path in the way of a verb that makes a folder.** The why and next stay as they are (`is in the way`,
    next: choose another path), and the owner is `whoever put <path> there`.
  - **Settled with cli as it built this:**
    - `ccwuji restore` moving request folders back: each is its own folder. Its other move errors take the owners
      join's do: MoveRefused and BranchElsewhere (the request branch at neither end of the move, since another
      op moved it) `this request's folder`, the rest none. restore only moves folders, so it never meets
      BranchCheckedOut, which only a verb that makes a folder can.
    - `ccwuji folder widen` and `ccwuji folder narrow`: a path whose record is a request or attempt folder is its
      own (a harness verb has no current folder, so the record's kind decides). Any other path is named the same
      way (`<path> is not a Wuji folder: <reason>`), with owner `whoever gave the path` and next `give ccwuji folder
      <verb> a folder Wuji made`. Neither makes a folder, so `is in the way` is never their words.
    - A zone folder's own NotAFolder: why `<path> is not a Wuji folder: <reason>`, owner `the zone's coordinator`,
      next `ask the zone coordinator to make the zone folder again`. It applies where the record was read as a zone
      folder's and is gone under the lock: widen, narrow, and a zone resolve's widen of its zone folder. When no
      record is found at read time, no kind is known, and widen and narrow use the words for any other path above.
    - An agent verb in a folder with no record keeps the words below, even if it was once a zone folder. `ccwuji
      need`, which runs only in request folders, names `this request`.
    - `ccwuji folder refresh` can make a zone folder at its path, so a path in its way keeps `is in the way`.
    - An agent verb run in a folder with no Wuji record at all (a plain worktree or clone): no request exists
      there, so the owner is `whoever makes Wuji folders in this repository` (ADR 0166); the why and the next are
      the own folder's.
    - An own-folder NotAFolder is always a refusal, exit 3, with the own next, wherever it is met. That includes a
      record rewrite, where it used to be an exit 5 failure whose next was a repeat. A repeat cannot bring back a
      missing record.
  - **The folder context's other refusals** (cli #28006; verbs context_report and actor_for):
    - An agent verb run in a zone folder (other than status and resolve, "Actor" above): owner `the zone's
      coordinator`, as a zone folder's own NotAFolder has it.
    - Not inside a git repository, for an agent verb: Wuji's own line `<dir> is in no git repository` is dropped and
      git's error text stays as the line, since it can name the real cause (an ownership refusal among them); owner
      `whoever ran this command`, next `run it inside a Wuji folder`. join is an agent verb ("The agent verbs"
      above) and takes these words. So do the harness verbs that read the folder context (`folder widen`, `narrow`,
      `attempts`, `drop`, `keep` and `release`, snapshot, commit-files), since each also runs inside a folder (cli
      #28062). Each of these takes the agent words wherever it meets the arm first, the shell's config read
      included. Every other verb reads no folder context and meets the same arm through verbs' repository_report,
      keeping its words: dir line, owner `whoever sets up Wuji in this repository`, next `run ccwuji <verb> inside
      the git repository`. That holds for init, log, `folder new` and restore, for the verbs the shell loads config
      for (land, publish, sweep, zone, push, disk and the rest; `folder zone`, `request`, `restart` and `refresh`),
      for stats, and for a repository read a folder-context verb makes after its context or config read
      (commit-files' toplevel read) (cli #28103).
    - A folder record Wuji cannot read (FolderError::Record, `the folder record is not one Wuji writes`): owner
      `whoever makes Wuji folders in this repository`, next `ask whoever makes Wuji folders in this repository to
      make it again`, as for a folder with no record (above).
- A commit hook's refusal (gitio's `HookedCommitRefusal`: save, the save `ccwuji join` makes, squash, commit-files) is
  exit 3. The text names the hook, its exit code and what did not move, then gives one `output: <line>` per line the
  hook wrote. `--json` adds `hook` (`pre-commit` or `commit-msg`), `code` (the hook's exit code, or 128 plus the
  signal that killed it: always a number) and `output` (its stdout then its stderr as one text, as gitio gives them).
  The owner is whoever maintains that hook; next: `fix what it reports, then <the repeat>`.
  - **The repeat** in this next and the signing one below is the command line that runs the verb again as
    written: the verb's own repeat, as it already words it in its other refusals, with its subcommand and the
    flags it needs (`ccwuji folder keep <k>`, `ccwuji resolve --actor <name>` in a zone folder, `ccwuji after-publish
    --move ... --actor <name>`, `ccwuji squash <zone> --fix <request>`, `ccwuji save "<sentence>"`), each value
    through the quoting rule. A bare `ccwuji <verb>` that cannot run is never given.
- **A commit that could not be signed** (ADR 0093; gitio SigningFailed, SPEC-gitio "Signed commits"): every verb
  that writes a commit answers it alike: exit 5, outcome `signing-failed`, nothing committed and no ref moved by
  that step. The first line is `the commit could not be signed: commit.gpgSign is on in this repository's git
  config`, then one `output: <line>` per line the signer wrote. The owner is `whoever holds the signing key`.
  The next is `make the signing key available to git without a prompt (unlock it in gpg-agent or ssh-agent), then
  <the repeat>` (above). A repeat is safe, as every verb's is.
  JSON adds `output`, the signer's text, as the hook refusal has it.
  - What a step before the signing moved (save's snapshot, a pending folder move finished, after-publish's zones
    already moved before this one) keeps its line first, then the signing lines, as a hook refusal after them is
    answered.
  - No commit of that step is referenced: no ref moves to it. A replay that signed some commits before one failed
    leaves those in the store, unreferenced, and git's gc takes them. cli prints no line for them.
- One exception: `ccwuji guard-hook` allows silently (exit 0, nothing on stdout or stderr, also with `--json`);
  it prints only a refusal or a failure.

## Exit codes
| Code | Meaning |
|---|---|
| 0 | done, or already done (a repeat) |
| 1 | conflict: files listed, `next: ccwuji resolve` |
| 2 | usage or configuration: the command line could not be read, the command ran outside a git repository (not-a-repository), or the config or guard.json it needs is missing (no-config, no-guard-config) or cannot be read (bad-config) |
| 3 | refused: the text says why, who owns it, what to do (a worktree with no folder record is not-a-folder) |
| 4 | busy: a lock is held or a landing is in flight; repeat later |
| 5 | failure: git or the disk failed; repeat is safe. Nothing half-done is left, except that git failing inside the op log may leave an op's intent open, which the repeat's recover finishes or rolls back (SPEC-oplog) |

- **The common dir.** A verb that needs the repository's common dir (for its locks, its op log or Wuji's state)
  asks git for it before it takes a lock or writes anything. When git cannot name it, the verb answers exit 5,
  outcome `failed`, the one line `git could not name the repository's common dir`, next `repeat the same command`,
  with nothing written.

## Overrides for Wuji's own rules (ADR 0140)
- **A policy refusal** is one where Wuji chooses to stop an action that git could carry out safely: a threshold, a
  required condition, or a host or platform limit. An **operational refusal** is one where the action cannot be done
  correctly: a conflict, a lease or expected value that no longer holds, a missing commit, bad input, a held lock, or
  git or the disk failing. Operational refusals take no override.
- **Every policy refusal has a configurable override.** It is a config key (01 "Config") or a flag, as its scope
  needs: one call, one folder, or the repository. Its default keeps today's behaviour, so an existing repository
  sees no change.
- **Each override is written in the spec beside its rule,** with four things: the default, the setting, its scope,
  and its effect.
- **The refusal names its setting.** A policy refusal's text, or its next, names the key or flag that would allow the
  action, and its scope.
- **Both modes are tested:** the refusal with the default, and the action allowed with the setting.
- **No blanket bypass.** Each setting allows one rule's action and nothing else. No setting turns Wuji's checks off
  as a whole.
- **Existing rules.** A policy refusal written before ADR 0140 without an override gets one in the order Bob sets.
  Until then it stands as written. A new policy refusal carries its override from the start.

## Earlier versions of Wuji (ADR 0141)
This section binds every order in every Wuji spec, not only cli's.
- **No backward-compatibility requirement, for now.** No active or planned order carries scope that exists only
  for an earlier version of Wuji. That means no legacy alias or old spelling, no fallback to an earlier form, no
  migration of state an earlier version wrote, no reader kept only for an earlier record or file format, no release
  blocker held for an earlier version, and no test that exists only for one. Such a line in an unbuilt order is
  dropped from it.
- **An interface change moves its current callers.** When a public function, trait, record or file format changes,
  every caller in the workspace changes in the same set, coordinated through the orchestrator. Nothing keeps the old
  form beside the new one.
- **A concrete need goes to Bob first.** A case that needs compatibility goes to the orchestrator, for Bob, with the
  example (the repository or tool that would break), before any compatibility work is written.
- **No data is deleted for it.** Dropping compatibility never permits Wuji to delete or rewrite state an earlier
  version wrote: refs, the op log, records, config or hooks.
- **What is built stays until Bob orders its removal.** The paths already built for earlier versions, such as the
  rename's move and the old names' readers (01 "Arguments", SPEC-oplog "The rename's move"), keep working as their
  sections say.

## Operation key
As built in 0.9.4 (ADR 0092 records the change from the earlier text):
- `--key` names the lock's holder in every verb that takes a lock. Without it the cli
  derives one from the verb, the folder and the values it is about to move (ref, old, new), of the form
  `<verb>-<16 hex of FNV-1a 64>` over those values.
- Two verbs also record it as the op's key, where `ccwuji log --key` finds it: `ccwuji restore`, and
  `ccwuji commit-files` in a zone folder (its zone commit op). For restore, the key is also its repeat safety: a
  done record with the key gives the moves of a repeat.
- Every other verb's ops carry keys built by the crate that writes them (folders, join, snapshot, land),
  and one verb may write several ops. undo's op key is `undo:<op id>`, its repeat safety. need writes no op.
- Repeat safety is never `--key`'s, except restore's: save is repeat-safe because a folder equal to HEAD writes
  nothing; squash answers Same, land Landed, back-out NothingToBackOut, publish by its push intent, after-publish
  Current for a zone already on origin, guard install by its installed check. The read-only verbs (would-merge,
  rereview, guard status, guard-hook) write no op.
- Help says no more than this: a usage line shows `[--key <operation key>]`, and nothing says the key is recorded
  by any verb but these two.

## The tokens-saved record (WO-cli-savings-session)
- A verb that replaces git output an agent would otherwise read appends one line to `savings.jsonl`, counted against
  that git output (the baseline is what the agent would read without Wuji).
- Where (ADR 0028): `savings.jsonl` is in `$XDG_STATE_HOME/ccwuji/`, and the record's user config is
  `$XDG_CONFIG_HOME/ccwuji/config.json`. An XDG variable that is unset, empty or not an absolute path is ignored, as
  the XDG Base Directory spec says, and `$HOME/.local/state/ccwuji/` and `$HOME/.config/ccwuji/` are used. `$HOME`
  here is the home folder of SPEC-platforms: `USERPROFILE` on Windows (ADR 0030). The files the record kept under
  `mortar/` before the rename are neither read nor moved.
- **Always recorded** (ADR 0090). Every answer that carries savings appends its line, whatever the switch below
  says, plain or `--json`, with `CODETEAM_SESSION` set or not. Bob: "The tool always records its tokens-saved
  estimates on the machine, whatever the setting." A line that cannot be written is dropped with no line printed
  and no change of exit, as before.
- Each line is `{"time", "repo", "folder", "verb", "output_tokens", "baseline_tokens", "session"}`, in that order:
  - `time`: UTC, RFC 3339, to the second.
  - `repo`: the repository's common git dir, as the MOOT-aware record's is, or null outside a repository.
  - `folder`: the folder the verb ran in.
  - `session`: `CODETEAM_SESSION` when set and not empty, else null. codeteam-jj's deck totals only lines whose
    `session` matches.
  - Lines written before `repo` was recorded have no `repo` key and are read as `repo` null.
- Gortex's per-file caps (each file once per session, at most 8 per call) do not apply: the count has no files.
- **The line is off by default** (ADR 0090). Bob: "Off by default. It prints only when switched on: a setting in
  the tool's own config, or a public environment variable named for the tool". The first of these that answers
  decides whether a plain answer prints its line:
  1. `CCWUJI_TOKENS_SAVED` for the run: `1` on, `0` off; any other value, or none, does not answer.
  2. `savings_line` in the user config file above: `true` on, `false` off. The file is read as now: a missing
     file, no such key, a value that is not a boolean, or text that does not parse does not answer.
  3. `CODETEAM_SESSION` set and not empty: on. So nothing changes for codeteam's teams.
  4. Otherwise: off.
- **The line** (ADR 0031) gives the number only: `[ccwuji] tokens saved ≈ <N> (<P>%), estimate`. Bob: "Remove
  every instruction to the agent". It never asks or tells the agent to say, sum or report anything; what an
  agent says in its reply is its harness's business.
- **What the switch does not change.** It decides only whether the line is printed. `--json` always carries the
  `savings` object, and `ccwuji help <verb>` always says what it is counted against ("tokens saved is counted
  against: ...").
- **The report** is in `ccwuji stats` (SPEC-cli 05, ADR 0090).

## The MOOT-aware mode (ADR 0087)
Bob: "all the tools should become moot aware mode that can log agentic trends and states into moot". In this mode
Wuji hands MOOT a record of each event an agent team meets: the collisions, conflicts, pauses, recoveries, undos and
refusals whose trend tells the team where its work keeps running into trouble.
- **Off unless asked.** On when the config's `moot` is true (`ccwuji init --moot`), or when `CCWUJI_MOOT` is `1` for
  the run. `CCWUJI_MOOT=0` turns it off for the run whatever the config says; any other value, or none, leaves the
  config's answer. With the mode off, or with no `mootx01` found, Wuji runs exactly as it does without this section:
  no process started, no file written, no line printed. cli still reads the repository's config to learn the
  switch, as every verb reads it, unless `CCWUJI_MOOT` is `1` or `0`; then the config is not read for it.
- **What it logs.** After a verb has written its answer, cli builds at most one record from that answer, when the
  answer carries one or more of these events; any other answer (a status, a save, a join that joined, a landing that
  landed) sends nothing:
  - `conflict`: a join or a resolve that answers exit 1;
  - `pause`: an after-publish, or after-publish in hotfix mode (06), that paused a zone's replay in its zone folder (ADR 0079);
  - `resolved`: a resolve that finished a join's rebase or a zone's replay;
  - `collision`: an overlap answer that names at least one pair of open requests changing the same paths;
  - `recovery`: a verb whose start-up recover (oplog recover, under the verb's lock) closed one or more intents a
    killed run left;
  - `undo`: an undo, or a restore, that moved a ref;
  - `refusal`: every exit 3 answer from any verb, guard-hook's refusals included, and an exit 2 answer whose verb
    is one of the seven agent verbs (an agent's usage mistake, such as `--actor` on `ccwuji join`).
- **The record** is one JSON object: `ccwuji` (the version), `time` (UTC, RFC 3339, to the second), `kinds` (the
  events above that hold, in that order), `verb`, `outcome`, `exit`, `repo` (the repository's common git dir),
  `folder` (the top of the folder the verb ran in, or null), `zone` and `request` (from the folder record, else from
  the verb's arguments, else null), `actor`, `why` (the answer's first line), `owner` (or null), `next`, `paths`
  (the conflicted or overlapping paths, at most 50, else empty) with `paths_more` (how many were left out), `ops`
  (for `recovery`, each closed intent as {`op`, `closed`}: its op id and `done` or `rolled-back`; else empty) and
  `session` (`CODETEAM_SESSION` when set and not empty, else null). Commit and change ids are full, as in `--json`.
- **How it reaches MOOT: MOOT's own command line.** cli finds `mootx01` on an absolute PATH entry, as it finds git
  (SPEC-gitio): on Windows as `mootx01.exe` only, never through PATHEXT, and starts `mootx01 query write_journal -- --content <record> --tags ccwuji,ccwuji-<kind>...` (one
  tag for each kind), with no shell, its stdin, stdout and stderr null, in a process group of its own (on Windows
  detached, in a new process group), and never waits for it or reads its answer. At most one process per answer. No
  `mootx01` found: nothing is started. A start that fails is dropped with no line and no change of exit.
- **Never in the way.** The answer, its exit code, its plain text and its `--json` are the same bytes as with the
  mode off: the record is built after the answer is written, and any fault in building it or starting `mootx01`
  drops the record. The verb waits for nothing MOOT does, so a `mootx01` that never returns, or that fails, changes
  nothing a caller sees.
- **cli alone.** The mode lives in one cli module: cli holds the answer, the folder record, the config and, from its
  lock helpers, oplog recover's closed records, which those helpers now keep for it instead of dropping. No other
  crate learns of MOOT, gitio still runs only git, and no dependency is added. From wave 5 (00 "Wave 5", ADR 0147)
  the module stays in the program as one more rendering of the answer: verbs' answer carries the folder, zone,
  request and actor, the closed intents and the config's `moot`, the program reads `CCWUJI_MOOT` and
  `CODETEAM_SESSION`, decides the kinds and builds the record from those, and starts `mootx01` through
  wuji-system's start_detached. verbs learns nothing of MOOT.
- **Help.** `ccwuji help` adds one paragraph after the tokens-saved one: `MOOT-aware mode: with "moot": true in the
  config (ccwuji init --moot) or CCWUJI_MOOT=1, each conflict, pause, resolve, collision, recovery, undo and refusal
  is handed to MOOT (mootx01 query write_journal) when mootx01 is on PATH, without waiting for it; CCWUJI_MOOT=0
  turns it off for one run.`
- **Tests, none needing MOOT.** ZUT: the switch over config and environment as data; the event decision (verb,
  answer, folder kind and recover records in, kinds or none out) over each kind and over routine answers; the
  record's JSON, the 50-path cap included; the argument list. Integration (cli), in throwaway repositories with a
  fake `mootx01` first on an absolute PATH entry (a script that writes its arguments to a file the test names), and
  no sleeps or timers: with the mode off it is never started; with it on, a conflicted join, a refused agent verb,
  an overlap with a collision, an undo, and the run after a killed land (testkit's kill shim) each start it once,
  with the record's kinds and fields; a save that saves and a join that joins start nothing; plain and `--json`
  output and the exit are the same with the mode on and off; a fake that does not return until the test lets it
  go, and one that exits 1, leave the answer and the exit as they are, and the verb returns before the fake ends;
  with no `mootx01` on PATH the answer is the same and nothing is started; `CCWUJI_MOOT=0` over a config that is on
  starts nothing, and `CCWUJI_MOOT=1` over one that is off starts it.
