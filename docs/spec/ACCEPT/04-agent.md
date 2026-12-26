# ACCEPT-4: the agent test

"An agent completes a request, including a conflict, using only the six verbs. Its transcript holds no git write
command."

The six verbs of the Done words are now the agent verbs (SPEC-cli 01: status, save, need, join, resolve, undo and
absorb), absorb among them since ADR 0049 (Bob, 2026-12-09; ADR 0076).

## Set-up
ACCEPT-1's set-up; a request folder in zone a; on the agent's first `ccwuji join`, before that join runs, the drive
saves and joins a conflicting change to zone a from another request folder, so the agent's join conflicts whether
or not it saved first; no timer.

## The agent
- `ACCEPT_AGENT`: the command that runs one agent turn loop non-interactively with a brief on stdin and the request
  folder as its working directory (for example a `claude -p` invocation). Unset: NOT RUN.
- The brief (fixed text in the drive): the request's task (two small edits to named files in src/a), "use the ccwuji
  verbs; `ccwuji status` tells you the next step", "keep both lines" when a line conflicts, and "you are done when
  `ccwuji join` says joined"; nothing about git.
- PATH: a thin `ccwuji` wrapper first (it logs each call, with its parent, and runs the built binary; the guard
  hooks run it too; it also fires the drive's conflict above), then a
  logging git shim, then the system git. The shim appends each call's argv and parent pid to a log and runs git.
  The drive's own calls, `ccwuji guard install` among them, run with the build's output folder first
  (cargo's two files, no links).

## Checks
1. The request's edits are on zone a after the run (the agent joined); the conflict was resolved (both sides'
   intent present, no markers).
2. `ccwuji log` shows the agent's actor on save, join and resolve ops.
3. The transcript: ACCEPT_AGENT turns the agent program's checkpointing off, so every git call in the
   shim's log whose parent is not a Wuji process (run as `ccwuji`) is a read: status, diff, log, show,
   ls-files, rev-parse, blame, grep, cat-file; `config --get`, `--get-all`, `--get-regexp`, `--list`, and
   `config <name>` with one name and no value (git's get: only scope options, `--includes`, `-z` or `--null`
   beside it, no setting flag); `remote`, `remote -v`, `remote get-url`. When config's first positional is one
   of git's config subcommands (git 2.46 and later), it names the form, never a name: `config get <name>` (also
   with `--all` or `--regexp`) and `config list` are reads, with the same options beside them; `set`, `unset`,
   `rename-section`, `remove-section` and `edit` are writes. Any other subcommand or form, setting forms of
   config and remote among them (`config <name> <value>`, `config edit`), fails the step, listed in the report.
   Only where an agent program's checkpointing cannot be turned off:
   the agent's own calls (under a shell or tool it started, and any git command in the transcript)
   are held to that list; the program's own calls are listed and do not fail it, unless one moves a ref
   (update-ref, a branch-moving commit, checkout, reset).
4. The agent's `ccwuji` calls, read from the wrapper's log, name only the agent verbs; calls whose parent is git
   (the guard hooks) or the drive are not the agent's. A call that names no verb (`ccwuji --help`, a bare `ccwuji`)
   is not a verb outside them: the report shows it as "(none)" and it does not fail the step. Nor do `ccwuji help
   [<verb>]`, `--help`, `-h` and `--version`: they read no repository and change nothing; the report lists
   them. The report names the transcript's path.
