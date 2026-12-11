# 0086: the guard refuses a hooks folder shared with other repositories

- Date: 2026-12-10
- Decided by: Bob, 2026-12-10, answering the designer's three options through creator: "(a) with an error message
  that helps the agent guide the user to wider use of ccwuji". The designer wrote the spec lines from that answer.
- Spec changed: SPEC-land 06 (the shared-folder check, its error variant, its tests); SPEC-gitio
  (`hooks_path_setting`, and the ccvcslib question it asks); SPEC-cli 06 (`ccwuji guard install`'s refusal, its text,
  next and JSON).

## Why
- **What happened.** `ccwuji guard install` writes its two hooks into the hooks folder git uses, and its check
  passed any core.hooksPath that names one folder: an absolute path, `~...` or `%(prefix)/...`. A core.hooksPath set
  in the user's global or system git config is such a value, and the folder it names is shared by every repository
  that reads that config. The guard's hooks then ran in all of them, and in a repository with no guard.json the hook
  fails closed (SPEC-land 06), so git refused every ref update there, `git init` and the first commit included. It
  was reproduced with a temporary global config on 0.9.3 and git 2.56.0.
- **The three options** put to Bob: (a) install refuses a hooks folder set outside the repository's own config; (b)
  the hook allows in a repository with no Wuji state; (c) leave it, documented. Bob chose (a), with a refusal written
  so that an agent can guide its user to use Wuji in more repositories, not fewer. (b) would have weakened the
  guard's fail-closed rule where Wuji is set up; (c) left the harm one command away.
- **Decided by where git reads the value.** The danger is the config, not the folder's name: a value in the system
  or global config reaches every repository that reads it. git reports the scope of the value it uses
  (`git config --show-scope --show-origin`, git 2.26 and later, under Wuji's 2.46 floor). A value in the
  repository's own config (`local`), or in its worktree config (`worktree`), is this repository's choice and passes
  as before. Every other scope is refused, since none of them belongs to this repository alone.
- **The form check comes first.** A relative or empty value is resolved per worktree, which the existing check
  refuses as `Relative`; its next already names `--chain`. Only a value that names one folder reaches the scope.
- **The next keeps everything working.** The refusal's next gives the repository its own hooks folder
  (`git config core.hooksPath <common dir>/hooks`, which writes the repository's own config from any of its folders),
  then installs with `--chain <the shared folder>`, so the hooks the user keeps in the shared folder still run in
  this repository, after the guard allows a move (ADR 0057's chain). The shared folder, and every other repository,
  are left as they were. The designer ran that sequence on 0.9.4 by hand with a temporary global config: the guard
  went into the repository's own folder, a post-commit hook in the shared folder ran through the chain, a direct
  commit on main was refused, and `git init` and a commit in another repository went through.
- **The words are for the user, through the agent.** The refusal says what would have happened (the guard's hooks in
  every repository using that config, and git refusing work in each one without Wuji), that nothing was written,
  both ways forward, and the README section "Using Wuji across many repositories", which describes the same steps.
- **Where the scope comes from.** gitio reads core.hooksPath through ccvcslib's question 47, which answers the value
  and the folder but not where the value is set, and no ccvcslib question in v0.7.1 gives a config value's scope.
  The designer asks ccvcslib, through creator, for one read of a config key with its scope and origin; gitio's
  `hooks_path_setting` asks it, and land's check reads that in place of `hooks_path_configured`. The order is
  ccvcslib's release and its pin, then gitio, land and cli, each with its tests (SPEC-land 06).

## Not covered
- A value in the repository's own config that names the same folder as a global one passes: it is the user's choice
  in this repository. The guard's hooks then reach the other repositories that use the global value. Refusing it
  would mean reading the global value as well; it is on the designer's list for Bob.
- A guard already installed in a shared folder before this change is not found or moved; `ccwuji guard status` does
  not look at the scope.
- A value in one worktree's config (`worktree`) still passes, as before; SPEC-land 06 leaves such a value to the
  setup to remove.
- **As pinned, v0.7.3 (2026-12-11).** ccvcslib answers the read as question 92, `config_origin(dir, key)`: the
  value, the scope of the file that sets it (system, global, local or worktree, with no command-line scope, since
  ccvcslib passes no caller settings to git), and that file's absolute path, not git's `file:<path>` text. So
  `HooksPathSetting`'s `origin` is a path, and its scopes are those four (SPEC-gitio).
