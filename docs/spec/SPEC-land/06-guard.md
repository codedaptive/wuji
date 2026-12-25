# WO-land-6: the guard

Only Wuji moves integration, origin and the protected branches (14-promote.md, ADR 0103). Two git hooks, both
calling the binary; the decision is a pure function in land.

## guard_install_chained(git, refs, chain, protected) / guard_status(git)
- Writes `<common>/wuji/guard.json` {origin_branch, integration_branch, remote} and two hooks in the store's
  hooks dir (gitio hooks_path, honouring core.hooksPath): `reference-transaction` and `pre-push`, each one line
  running `ccwuji guard-hook <name>` after `#!/bin/sh`. On Windows the scripts are the same, and no exec bit is set
  or read: git for Windows runs a hook that begins `#!` with its own sh, which finds `ccwuji.exe` by the bare name
  (SPEC-platforms). A hook already there that is not Wuji's: refused, naming the file; Wuji
  never overwrites it. Repeat-safe. Worktrees share the store's hooks, so every folder is covered.
- **Chained hooks** (ADR 0057). `guard_install_chained` takes an optional `chain`: the repository's own hooks folder, as
  core.hooksPath would be written (absolute, or relative to the top of each worktree). guard.json records it.
  Install writes, beside Wuji's two hooks, one more for each file the chain folder holds (read from the worktree
  install runs in) that has a git hook's name, each the same one line `ccwuji guard-hook <name>`; these count as
  Wuji's own. A chain that resolves to the hooks dir itself is refused. With a chain, `guard-hook <name>` decides
  as before for Wuji's two; on allow, and for any other name at once, it runs `<chain>/<name>` when that file is
  there and git would run it, resolved against the top of the worktree the hook runs in (with no worktree, the git
  dir: below), with the same arguments and the same input bytes, its output passed through, and exits with its
  exit code. On refuse it runs nothing.
  No file there: exit 0, as before. guard_status names the chain and each chain file with no hook of Wuji's to
  run it (added since install; next: `ccwuji guard install` again).
  So a repository with its own hooks keeps them under the guard: its hooks folder moves to its own place (the
  foreign hook's refusal next says so), core.hooksPath is set to a folder every worktree shares, and install is
  given the old folder as its chain. A worktree's own config that sets core.hooksPath is setup's to remove.
  - A git hook's name is one of githooks(5)'s, a fixed list in land. guard.json keeps the chain as written. An
    absolute chain is used as it is, and nothing is read to resolve it. A relative one is resolved against the top
    of the worktree the command or the hook runs in. A hook that runs with no worktree (a bare repository, as for
    every ref transaction run in a bare store itself) resolves it against the git dir instead, the store: git runs
    the hook there and reads a relative core.hooksPath against it (githooks(5); git 2.56 answers `rev-parse
    --show-toplevel` there with "this operation must be run in a work tree"). That holds wherever git was started:
    the chain never follows the caller's folder, as git's own lookup does when it is given `--git-dir` from another
    folder. Whether a run has no worktree is decided by one pure rule in wuji-types (ADR 0150), which land's chain
    checks (chain_hooks, check_chain) and cli's guard-hook all call, from what gitio already answers. An absolute
    chain reads nothing. For a relative one: when toplevel answers, its top is the base. When toplevel fails, the
    base is the git dir only if the store is bare and the run is in the store itself: worktree_list's first entry
    (the main one, which git lists first) is bare, and git_dir is the common dir (the same folder, compared by
    realpath_forgiving). Otherwise the toplevel failure stands, and so it does when worktree_list, git_dir or
    common_dir fails while the rule reads it. A failure to read the top is never taken as bare
    on its own. The toplevel failure that stands, in a linked worktree of a bare store as anywhere else, is a Git
    failure (exit 5); a worktree_list, git_dir or common_dir failure is never answered in its place. Git would run a file that
    is a regular file, or a symlink to one, with an exec bit; on Windows any such file. The chain is the hooks dir
    itself when their canonical paths are equal. A chain `pre-push` or `reference-transaction` needs no hook of its
    own: Wuji's runs it after allowing.
- The script Wuji wrote before the rename (`exec mortar guard-hook <name>` after `#!/bin/sh`, exactly) counts as
  Wuji's own: guard_install_chained replaces it. land also gives the rename's hook step (SPEC-oplog "The rename's move",
  step 2): each hook in the store's hooks dir whose text is exactly that old script is rewritten to the new one, and
  every other hook is left as it is. cli runs it after oplog's folder step and before its refs step.
- guard_status names whose each hook is; a hook guard_install_chained wrote is labelled `wuji` (ADR 0028). An old script
  never reaches it, since the rename's hook step runs first.
- **Protected branches** (ADR 0103). guard.json also holds `protected`, a list of branch names beyond the origin
  branch, in the order given, each once, as a JSON array of strings. An absent key reads as an empty list, so a guard.json written before it reads as before; the key is written only when the
  list is not empty. guard_install_chained takes the list beside `refs` and `chain` and writes it. Each name must make
  a well-formed `refs/heads/<name>` (gitio check_ref_format), and the origin and integration branches are not names
  of it, since the guard holds them already; the caller (cli, SPEC-cli 06) checks both before the install. A listed
  branch need not exist yet: promote creates it (14). guard_status answers the list (GuardState's `protected`), and
  read_guard_file answers it with the refs and the chain, for guard-hook and promote. guard_uninstall deletes
  guard.json, and the list with it.
- A core.hooksPath that git resolves per worktree is refused before anything is written, guard.json included. The
  value is judged as written in the config, without expanding it. Unset, an absolute path, a value starting with
  `~` (git expands `~`, `~/` and `~user/` to a home folder) and a value starting with `%(prefix)/` (git expands it
  under its install prefix) each name one folder that every worktree shares, so they pass. Any other value, the
  empty one included, is refused naming the value: git resolves it against the top of each worktree, so hooks
  written for one folder would leave the others unguarded. A value git cannot read (a broken config, a non-UTF-8
  value) is a Git failure. A `~user/` value naming no user passes the check; git cannot expand it, so
  guard_install_chained's first git read fails as a Git failure, before anything is written (git 2.56: every git command
  in that repository fails the same way).
- On Windows (SPEC-platforms On Windows 11) a value starting with `/` or `\` also passes: git does not resolve it
  against the worktree top but reads it as one folder (the top of the current drive, or under Git for Windows'
  install), and guard_install_chained writes where `hooks_path` says. A drive-relative value such as `C:x` is refused.
- **A hooks folder shared with other repositories is refused** (ADR 0086, Bob: "(a) with an error message that
  helps the agent guide the user to wider use of ccwuji"). A value that passes the check above, but that git reads
  from a config outside this repository's own, names a folder every repository using that config shares: the
  guard's hooks there would run in all of them, and in each one with no guard.json they fail closed, so git refuses
  every ref update there, `git init` included. So the check also reads where the value is set (gitio
  `hooks_path_setting`, SPEC-gitio): set in the system or the global config (not the repository's own, `local`, nor
  its worktree config, `worktree`), it is refused before anything is written, guard.json
  included, naming the value, the scope and the file git names for it. Unset, or set in `local` or `worktree`,
  passes on to the install as before. The form check runs first, so a relative or empty value is refused as
  Relative whatever its scope. The decision is on the value git uses, the last one it reads: a value set in the
  repository's own config overrides a global one and passes, even when it names the same folder (ADR 0086, "Not
  covered").
- How: land exports a check with its own error type (`HooksPathError`), not a GuardError variant, built on a pure
  decision over the value as written and its scope: the forms above pass, anything else is refused as
  `Relative { value }`, and empty fails closed; then a passing value set outside `local` and `worktree` is refused as
  `Shared { value, scope, origin, folder }`, `folder` being the hooks folder git resolves it to (gitio `hooks_path`).
  guard_install_chained's doc says its caller runs the check first. `ccwuji guard install` runs it before
  guard_install_chained and refuses with exit 3: Relative with next `set core.hooksPath to an absolute folder, then
  ccwuji guard install --actor <name> --chain <the old value>` (SPEC-cli 06), Shared with the text and next SPEC-cli
  06 gives, written for an agent to relay to its user.
- **guard_status runs the same check** (ADR 0094). It reads core.hooksPath's value and scope as the install check
  does. When the value would be refused as Shared, it answers the hooks it finds there as before and adds
  `shared: Some(SharedHooksPath { value, scope, origin, folder })` (GuardState's `shared`, the fields
  HooksPathError::Shared carries), else `shared: None`. That covers the case the install check
  cannot: a guard installed in a shared folder before ADR 0086, or a core.hooksPath set globally after the
  install. A Relative value is reported the same way, as `relative: Some(value)`. guard_status refuses nothing
  and writes nothing.
- **guard_uninstall(git) -> GuardRemoved** (ADR 0096, for `ccwuji uninit`, SPEC-cli 09). It reads core.hooksPath's
  value and scope as guard_status does.
  - Shared: it deletes nothing and answers `shared: Some(...)` with the hooks of Wuji's it found there.
  - Otherwise it deletes from the store's hooks dir (gitio hooks_path) each file whose text is exactly one of
    Wuji's scripts (the current `exec ccwuji guard-hook <name> "$@"` one, or the old `exec mortar` one above), for
    each of git's hook names. Then it deletes `guard.json`. Any other file is left.
  - It answers the hooks deleted, sorted, and the chain guard.json recorded, if any. It also answers core.hooksPath
    when this repository's own config (`local` or `worktree`) sets it, for cli's line. It changes no config.
  - Repeat-safe: no Wuji hook and no guard.json answers an empty list. A hook or guard.json that cannot be deleted
    is a failure (exit 5), naming the file, with the files already deleted staying deleted, so a repeat finishes.

## guard_decide(hook, input lines, refs, protected, op_moves) -> Allow | Refuse {why, owner, next}
- Pure. The caller (the cli's `ccwuji guard-hook`) reads guard.json into `refs`, WUJI_OP and its open intent's
  moves (oplog open_intent) into `op_moves` (None when WUJI_OP is unset or names no open intent; read only when
  guard_decide reads the input, so a committed or aborted run, whose exit git ignores, does not read it), and for
  pre-push the remote's push URLs. An input line that cannot be read is refused (fail closed); so is a
  missing guard.json while the hooks are installed.
- The guarded branches are the origin branch, the integration branch and each protected branch (ADR 0103). Every
  rule below for "the origin or integration branch" holds for a protected branch too, save the evidence lines,
  which are the origin branch's alone.
- reference-transaction, state `prepared`: a line moving `refs/heads/<origin_branch>` or
  `refs/heads/<integration_branch>` is allowed only when WUJI_OP names an open intent in the oplog that lists
  exactly this ref, old and new. Every other ref: allowed. States `committed` and `aborted`: allowed. A protected
  branch's line is decided the same way, an all-zero old value included: promote's creation of a listed branch is
  allowed only under its own intent (14).
- How the list reaches the decision (ADR 0103): each guard_decide form, guard_decide_with_evidence,
  guard_decide_with_hotfix and guard_decide_with_packs included, takes `protected: &[String]` right after `refs`.
  It is not a field of LandRefs: the cli's guard-hook reads it from guard.json and passes it, and an empty list
  decides exactly as before ADR 0103.
- A `ref:<target>` old or new value (a symbolic ref): on the origin or integration branch it is refused
  with only Wuji moves <ref>, whatever WUJI_OP says (an intent lists object IDs); on every other ref it is
  allowed. `ref:` with an empty target cannot be read, so it is refused (fail closed).
- A line on the origin or integration branch whose old and new are the same object ID (not all-zero) moves
  nothing, so it is allowed, as a checkout of that branch writes.
- **A pack of the refs** (ADR 0061). git's pack-refs (gc --auto, maintenance) on the files backend gives two
  transactions for each loose ref, neither moving its value: `0… X` (the copy into packed-refs) and `X 0…` (the
  loose file's removal). On the origin or integration branch, and on a ref under `refs/wuji/evidence/` (ADR
  0063), a create line `0… X` is allowed when the ref already resolves to X, and a delete line `X 0…` when
  packed-refs already holds X for it, so the ref still resolves to X after. Every other create or delete is refused
  as now. A line allowed as a pack's moves nothing, so the evidence lines below do not apply to it: it needs no
  publish evidence and no intent. The facts are read for each such ref the input names: its resolved value (gitio
  read_ref) and its packed value, by land's packed-refs reader over `<common>/packed-refs` (from wave 4 read
  through FileSystem's read, `<common>` from GitRepo's common_dir; a plain read of git's file: `<oid> SP <refname>` lines, the `#` header and `^` peel lines skipped; no value when the file is absent or
  has no line for the ref; a file that cannot be read gives no value, so a delete line that needs one is refused,
  fail closed). The cli passes them into the decision, which stays pure. The guard cannot tell a pack's removal from a hand-made delete of a
  ref whose loose and packed copies both hold X; that state lasts only through a pack (or a `--no-prune` one).
  Under the reftable backend git packs without these lines, so nothing changes there.
- How a pack is let through: `guard_decide_with_packs(hook, input, refs, protected, op_moves, rule, hotfix_rule,
  evidence, packs: &[RefFacts]) -> GuardVerdict` is guard_decide_with_hotfix with one difference: a create or
  delete line on a guarded branch (a protected one included) or an evidence ref is allowed when `packs` shows it as
  a pack's, by the rule above. With `packs` empty it decides exactly as guard_decide_with_hotfix. The caller reads
  `packs` with read_guard_packs, which takes `protected` after `refs`, so a protected branch's facts are read too.
  The cli's guard-hook calls this form, passing the config's hotfix list.
- pre-push: a line whose remote ref is the origin or integration branch on `remote` is allowed only under the same
  WUJI_OP rule (publish's op). The push is to `remote` when the hook's first argument is its name or its second
  (the URL) equals one of its push URLs (`git remote get-url --push --all`), exact text. Other remotes and
  refs: allowed.
- Evidence (10-evidence.md, ADR 0031): a line moving the origin branch, in either hook, to a commit that is not
  an ancestor of its old value is refused unless every item of the rule's `publish` list holds for that commit
  (an item `a|b` by any one of its names, 10 "The rule", ADR 0051), even under WUJI_OP; with no rule in the config
  it is refused too. A line on a ref under `refs/wuji/evidence/` is
  allowed only as a creation (old all-zero) under WUJI_OP, or as a pack's line ("A pack of the refs" above); every
  other move of one is refused. A pack's line on the origin branch is not a move, so it is not judged here.
- How: `guard_decide_with_evidence(hook, input, refs, protected, op_moves, rule: Option<&EvidenceRule>, evidence:
  &[OriginEvidence]) -> GuardVerdict` runs guard_decide first, and a refusal there stands; then it applies the
  evidence lines above. It stays pure: the caller reads the facts with `read_guard_evidence(git, hook, input,
  refs) -> Result<Vec<OriginEvidence>, GitError>`, one `OriginEvidence {old, new, backward, names}` per origin line,
  `backward` being whether `new` is an ancestor of `old` (a failed ancestor read counts as not backward, so the
  rule applies) and `names` the names of `new`'s readable records. An origin line with no fact of its own is
  refused (fail closed). The cli's guard-hook calls only these two.
- A hotfix (11-hotfix.md, ADR 0048): `guard_decide_with_hotfix(hook, input, refs, protected, op_moves, rule, hotfix_rule:
  Option<&HotfixRule>, evidence) -> GuardVerdict`, beside guard_decide_with_evidence, is that function with one
  difference. An origin line it would refuse for missing `publish` items passes when hotfix_rule is set and every
  one of its items holds for the commit, by the same rule. With no evidence rule (`rule` None) the line is refused
  as before, whatever names it carries, hotfix names included: the hotfix list stands in only for missing
  `publish` items. With no hotfix rule (`hotfix_rule` None) every line is decided exactly as
  guard_decide_with_evidence decides it. The refusal, here as in guard_decide_with_evidence, names the `publish`
  items that do not hold, in text as 10 "The rule" says: an item with alternatives as `one of <a>, <b>`, and the
  items separated by `; ` when any of them has alternatives (`without the publish evidence one of ccjin-proven,
  g7-passed; docs`).
  Every other line is decided as before. The cli's guard-hook calls it in
  place of guard_decide_with_evidence, passing the config's hotfix list, so a hotfix's push and its local move pass
  the guard with only the hotfix names recorded.
- Refusal text: why (only Wuji moves <ref>), who owns it (the landing surface), what to do (`ccwuji join`, or
  ask for a landing). On a protected branch the next is `ccwuji promote <branch> <commit>` and the owner whoever
  publishes this repository. A refusal for missing `publish` evidence says what to do as `record the evidence
  with ccwuji evidence add <name> <commit>, or ask for a landing`: a VCS step only, never a judgement of when the
  commit is proven (ADR 0156). Exit non-zero, so git aborts the transaction or the push.
- So a direct `git update-ref`, `git commit` on those branches, and `git push` to them are each refused, and
  Wuji's own move goes through.

## Tests
ZUT: guard_decide over every case as data, each case on a protected branch as well (ADR 0103): refused without an
intent, a creation and a forward move allowed under one listing it, a pack's lines allowed, a push to `remote`
refused without an intent and allowed under one, and a symbolic value refused; guard.json's parse with `protected`
absent, empty and holding two names; the hooks-path decision (unset, absolute, relative forms, empty); the
packed-refs reader over a file with a header, peel lines and none. ZIT (land, ADR 0063): in a throwaway repository
holding loose origin, integration and evidence refs, the reference-transaction input of a real `git pack-refs
--all` is recorded and fed, with the facts land's readers give, to the decision the cli's guard-hook calls, and
every line is allowed with an evidence rule set; a create of a ref that does not resolve to X and a delete of a ref
packed-refs does not hold are still refused. RIT (Nagatha): with the guard installed, update-ref, commit and push
against integration and origin are refused with nothing moved; land and publish pass; a foreign hook is not
overwritten; a relative core.hooksPath is refused with nothing written; with an absolute core.hooksPath installed
from one worktree, a direct update-ref on integration from another linked worktree is refused; `git pack-refs
--all` passes and every guarded and evidence ref resolves as before. cli's guard_runs (ADR 0057): in a bare
repository with the guard and a relative chain, an update-ref the guard allows, run in the store, exits 0 with
nothing run when the git dir holds no such file, and runs the file when it does; with an absolute chain the same
move runs that file.

Shared hooks folder (ADR 0086). Each test gives the git it starts a temporary global config with
`GIT_CONFIG_GLOBAL=<file>` (and a system one with `GIT_CONFIG_SYSTEM=<file>` and `GIT_CONFIG_NOSYSTEM` unset), so the
user's own config is never read or written. ZUT (land): the decision over value and scope as data: unset passes; an
absolute, `~` and `%(prefix)/` value passes in `local` and `worktree` and is Shared in `system` and `global`
(gitio's ConfigScope has no other); a relative or empty value is Relative in every scope. ZIT (land guard_zit): check_hooks_path on a
throwaway repository with an absolute core.hooksPath in a temporary global config is Shared naming `global`, the
file and the folder, and nothing is written in that folder or the repository's hooks dir; the same value set in the
repository's own config passes. ZIT (gitio): `hooks_path_setting` answers None unset, and the value, scope and
origin for a value set in the local, the worktree, the global and the system config, and for one in a file the
local config includes (scope `local`). cli's guard_runs: with an absolute core.hooksPath in a temporary global
config, `ccwuji guard install --actor <name>` exits 3, outcome `shared-hooks-folder`, with SPEC-cli 06's lines and
next, and no file in the shared folder or the hooks dir; then the next as printed (the `git config` step, then the
install with `--chain`) installs the guard in the repository's own hooks folder, a hook placed in the shared folder
runs on an allowed move, a direct move of the origin branch is refused, and a second repository using the global
config makes a commit and runs `git init` with exit 0.
