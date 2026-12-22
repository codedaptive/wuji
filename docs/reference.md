# Wuji reference

Every verb, the features behind them, and how Wuji sits beside git, pull requests and CI. The [README](../README.md)
has what Wuji is, the first run, what it needs and touches, its limits and how to remove it. This page describes
This tree reports Wuji 1.0.1. See [Unreleased](../CHANGELOG.md#unreleased) for changes since the tag. `ccwuji help` lists every verb; when this page and the program disagree, the program is right.

## Features in depth

The terminal output on this page is from Wuji 0.9.4, in a scratch repository with two zones, `api` (`src/api`) and `web`
(`src/web`), and two requests, `greeting` and `farewell`, that both change `src/api/greet.rs`.

### A folder per request

A request folder is a git worktree with sparse paths: it holds the request's own paths and the files at the top of
the repository, and nothing else. `ccwuji folder request` cuts it from the zone's branch and shares the zone
folder's build output into it as copy-on-write clones, so a new folder does not start with a cold build. That is
on macOS (APFS), and never a byte copy there. Windows has no copy-on-write clone, so the build output is copied
and takes its full size on disk; on Linux nothing is shared, and the command says so. When the
work turns out to need a file from elsewhere, `ccwuji need <path>...` adds it, or several in one call, and records
that the request reached outside its own paths.

Inside the folder the agent never says who it is. The folder says it:

```console
$ ccwuji status
[ccwuji] tokens saved ≈ 25 (37%), estimate

request farewell in zone api
untracked: src/api/bye.rs
there is work not yet saved
the zone has no commits this request has not taken in
next: ccwuji save "<sentence>"
```

### Join, and conflicts fixed in the folder

`ccwuji join` brings a request into its zone. If the zone has not moved, it joins. If the zone has moved, the
request is rebased onto it and the join stops there, so the tests can run again on what will actually be joined.
If the rebase conflicts, nothing moves:

```console
$ ccwuji join
no unsaved work
conflicted: commit 2866850681123ec1e6ba76f252349591649bf4d3 did not apply; no ref moved and the folder stays at the request tip
  src/api/greet.rs
ccwuji resolve writes both sides into these files with markers; fix them, then run ccwuji resolve again
next: ccwuji resolve
```

The agent asks for the conflict, sees both sides in the file, and fixes it:

```console
$ ccwuji resolve
files written: the conflicted versions of commit 2866850681123ec1e6ba76f252349591649bf4d3, markers included; no ref moved
  src/api/greet.rs
next: fix the files, then ccwuji resolve

$ cat src/api/greet.rs
<<<<<<< f39c58668e816caeae4720cf09aa82085cd844f7
fn greet() -> &str { "hello, team" }
=======
fn greet() -> &str { "hello, world" }
>>>>>>> 2866850681123ec1e6ba76f252349591649bf4d3
```

Once the markers are gone, the same command finishes the rebase, and the join goes through:

```console
$ ccwuji resolve
rebased: refs/heads/req/api/farewell moved from 2866850681123ec1e6ba76f252349591649bf4d3 to a5b91479024cdb29616cc8c071dc469c57f63fdf, replayed onto the zone; the folder moved with it; the snapshot ref moved as the work was saved first
the unit tests must run again
next: ccwuji join

$ ccwuji join
the folder stands at the last rebase's tip: 2866850681123ec1e6ba76f252349591649bf4d3 -> a5b91479024cdb29616cc8c071dc469c57f63fdf
no unsaved work
joined: refs/heads/zone/api moved forward from f39c58668e816caeae4720cf09aa82085cd844f7 to a5b91479024cdb29616cc8c071dc469c57f63fdf
next: wait for the zone's tests
```

`ccwuji overlap <zone>` names the open requests that change the same paths before anyone joins, so a harness can
see a conflict coming.

### Squash, would-merge and land

A zone's joined requests become one commit on the current main branch, with one change ID that stays the same when
the squash is made again, until the earlier squash reaches origin:

```console
$ ccwuji squash api --actor harness --message "Greetings for the team and the world"
squashed zone api as change mxymuxnuywzrrnvwppkxoyxnlstyrxuz: commit 84f12ecec15e3f6deaa1a1ae67bf927b5ca3b2fa
it squashes zone tip a5b91479024cdb29616cc8c071dc469c57f63fdf
requests: greeting, farewell
next: ccwuji would-merge 84f12ecec15e3f6deaa1a1ae67bf927b5ca3b2fa --actor <name>, then hand change mxymuxnuywzrrnvwppkxoyxnlstyrxuz (commit 84f12ecec15e3f6deaa1a1ae67bf927b5ca3b2fa) to review
```

`ccwuji would-merge` answers whether it would merge into integration, and writes nothing. `ccwuji land` moves
integration to the change; the caller runs its tests there. `ccwuji publish` pushes it and moves the main branch
when they pass, and `ccwuji back-out` puts integration back when they fail:

```console
$ ccwuji land 84f12ecec15e3f6deaa1a1ae67bf927b5ca3b2fa --actor harness
landed change mxymuxnuywzrrnvwppkxoyxnlstyrxuz (commit 84f12ecec15e3f6deaa1a1ae67bf927b5ca3b2fa): integration is at 84f12ecec15e3f6deaa1a1ae67bf927b5ca3b2fa
no integration folder to move
no evidence required by this repository's rule
next: run the integration tests on integration, then ccwuji publish --actor <name> when they pass, or ccwuji back-out --actor <name> when they fail

$ ccwuji publish --actor harness
published 84f12ecec15e3f6deaa1a1ae67bf927b5ca3b2fa: origin's main and the local main are at it
the landing state and the zone's squash ref are removed
no evidence required by this repository's rule
next: ccwuji after-publish api --actor <name>
```

The main branch only ever moves forward, and a reviewed squash commit is never rewritten. When a squash has to be
made again on a newer main branch, `ccwuji rereview` shows only what changed since the reviewed one, and says so
when the patch is the same. Wuji does not run tests or review code: the caller decides what may land, and Wuji
moves the commits.

### The operation log, undo and restore

Every move of a branch is recorded before it happens, with who asked and the value it replaced. An agent takes
back its own last step without knowing a commit hash:

```console
$ ccwuji undo
undid save op 18efee97a9e33b58-131c1-4
the undo is op 18efee97d9440be8-13344-2
the folder as it stood is kept in snapshot commit d859dae9e7894314e2392bc9ac213a18cea9338a
the files are untouched; the work shows as unsaved
next: ccwuji status
```

`ccwuji log` lists every operation, and `ccwuji restore <op id> <ref>...` sets refs back to their values as of one
of them. The same log is how Wuji recovers: a run that was killed between writing its intent and moving the ref is
settled by the next command, so repeating a command finishes the work once.

### Commands that are safe to repeat

Agents retry. A command that already did its work says so and exits 0:

```console
$ ccwuji publish --actor harness
no landing is waiting to be published
no evidence required by this repository's rule
next: nothing to do
```

Every move also names the value it expects to replace, so two agents that race for the same branch cannot
overwrite each other: one moves it, and the other is refused and nothing moves. Every operation is recorded in the
operation log under an operation key, which `ccwuji log` prints and `ccwuji log --key <operation key>` filters by.
In 1.0.1 two verbs record a key you pass with `--key`: `ccwuji restore`, and `ccwuji commit-files` in a zone
folder. The other verbs record keys of their own, and use yours only to name who holds the lock.

### The guard

After `ccwuji guard install`, only Wuji moves the integration and configured origin branches (`main` here). A direct move is refused by git
itself, with the reason and the way forward:

```console
$ git update-ref refs/heads/main HEAD~1
only Wuji moves refs/heads/main
owner: the landing surface: ccwuji land and ccwuji publish
next: bring your work in with `ccwuji join`, or ask for a landing
fatal: in 'prepared' phase, update aborted by the reference-transaction hook
```

To guard extra branches, run `ccwuji guard install --protect candidate --protect stable --actor you`.
Give the full list each time you change it. Omit both protection flags to keep the list. Use `--protect-none`
alone to clear it. Mixing the flags or listing origin or integration is usage (exit 2).
`ccwuji guard status --actor you` shows the list (`protected` in JSON).

Check the commit yourself. `ccwuji promote candidate <commit> --actor you` moves the listed branch forward
and pushes it, creating it if needed. It does not check the origin branch's evidence rule.

The guard is two git hooks. Git runs `ccwuji guard-hook`, not the operator. It stops accidents, not someone who sets out to work around it, and it never
overwrites a hook it did not write. [`SECURITY.md`](../SECURITY.md) says what it protects and what it does not.

### Tokens saved

An agent pays for every line of git output it reads. Where one Wuji answer replaces reading git's, the answer
can open with an estimate of what was saved, and `--json` carries the counts behind it (`savings`, in characters).
The `ccwuji status` above opened with one: `[ccwuji] tokens saved ≈ 25 (37%), estimate`.

Each figure compares the answer with the git output it replaces, counted at four characters to a token, as if all
of that output would have been read. For `ccwuji rereview` that is the `git diff` it stands in for, which is the
figure the [README](../README.md#4-why-try-it-what-we-measured) quotes. For `ccwuji would-merge` it is
`git log -p`, which is not the cheapest way to ask; `git merge-tree` answers in fewer tokens, so read would-merge's
figure as an overstatement.

The line is off unless switched on, and the examples on this page show it as if it were. The first switch that
answers decides: `CCWUJI_TOKENS_SAVED=1` or `0` for the run, then `"savings_line": true` or `false` in
`~/.config/ccwuji/config.json`, then `CODETEAM_SESSION` set and not empty. `--json` always keeps the counts, every
answer that carries one is recorded in `~/.local/state/ccwuji/savings.jsonl` whatever the switches say, and
`ccwuji stats --since <when>` sums that record per repository and in total.

## Commands

`ccwuji help` lists every verb with one line each, and the exit codes. `ccwuji help <verb>` and
`ccwuji <verb> --help` show one verb's usage; `ccwuji help operator` shows the harness's flow, from init to publish
and recovery. When this page and the program disagree, the program is right.

### The seven verbs an agent uses

Run inside a request folder Wuji made. They take no folder, zone or request argument, except `join --with` to name a partner zone or request: the folder you are in says
who you are. Each prints where things stand, with the next step as its last line, and each is safe to repeat.

| Verb | What it does |
|---|---|
| `ccwuji status` | Where the folder is, what has changed, whether the zone has moved, any conflict. It reads only |
| `ccwuji save "<sentence>" [--path <path>]...` | Keeps the work as a commit, with the one-line sentence as its subject. No staging and no branch names. With `--path`, only the named paths are committed (a folder covers what is under it, and `.` the whole tree), the rest stays unsaved, and a file the save rules leave out is saved when named |
| `ccwuji absorb` | Folds the folder's unsaved fixes into the request's own commits that last touched those lines. What has no single home is left unsaved and named. Refused in an attempt folder |
| `ccwuji join` | Joins the request to its zone, saving any unsaved work first. If the zone has moved, it rebases the request onto the zone and stops there, so the tests can run again; the next `ccwuji join` joins |
| `ccwuji resolve` | Puts the conflicted files in the folder with markers; run it again once they are fixed |
| `ccwuji need <path>...` | Adds one or more paths to the folder. A path outside the request's own paths is recorded as a gap. Every path is checked before anything changes: a refused or missing path, `.` included, is exit 3 with one line each, and nothing is added |
| `ccwuji undo` | Takes back the agent's own last save or absorb, or the last rebase or resolve step of a join, in its own folder |

### Setting up a repository

For the harness or person that runs the team. Add `--actor <name>` except on `install` and `uninstall`.

| Verb | What it does |
|---|---|
| `ccwuji init --origin <branch> --integration <branch> --remote <name> [--zone <zone>=[<path>[,<path>...]]]...` | Writes the config and nothing else: it makes no branch and contacts no remote. `--zone <zone>=` with nothing after `=` gives the zone no paths (its folder holds the top-level files only); `.` is the whole tree (`--zone app=.`). `--root-file`, `--build-dir`, `--floor-bytes` and `--replace` set the rest. `--cap-bytes <n>` sets the largest new file a save takes (5,242,880 bytes unless set); a larger one is named and left unsaved. Repeatable `--formatter <word>` gives the formatter's command one word at a time, and needs `--formatter-timeout <seconds>`. Repeatable `--save-refuse <pattern>` replaces the list of files a save refuses, and `--save-refuse-none` empties it. The evidence rule comes from repeatable `--require-land <item>`, `--require-publish <item>` and `--require-hotfix <item>`, or `--require-none`; an item is one name or names joined by `\|`, and holds when any one of them is recorded. Repeatable `--receipts <pattern>` names the receipt files a tool rewrites after every run (`--receipts 'validation/jin/**'` for ccjin's); a conflict on one settles to the side the work moves onto. `--receipts-none` empties the list. `--moot` turns on MOOT reporting; `--moot-off` turns it off |
| `ccwuji uninit` | Removes the guard, Wuji folders, branches, refs and state. Refuses if work would be lost. Leaves the remote and program alone |
| `ccwuji guard install [--chain <hooks folder>] [--protect <branch>]... [--protect-none]`, `ccwuji guard status` | Adds the guard's two git hooks; says whether the guard is in place. With `--chain`, the guard runs the repository's own hooks from that folder after it allows a move, so a repository with hooks of its own keeps them. A hooks folder shared through the system or global git config is refused (exit 3, `shared-hooks-folder`, nothing written), and `guard status` and `init` say so |
| `ccwuji install [--no-place] [--target <harness>[,<harness>...]] [--mode skill] [--location global\|local] [-y]` | Copies the program to `~/.local/bin` without root, then adds Wuji's skill file to the harnesses you pick. `--no-place` does the skill step alone. A `--target` harness whose folder is not in your home is refused (exit 3) and nothing is written |
| `ccwuji uninstall` | Removes exactly what `ccwuji install` placed, and nothing else |
| `ccwuji folder zone <zone> <path> [--start <commit>]` | Makes or refills a zone's folder |
| `ccwuji folder refresh <zone folder path> [--with <zone>]...` | Brings a zone folder to the zone branch's tip, so a zone's tests can run between publishes. With `--with`, puts it on a merge of the zone with each named partner zone for one run; a plain refresh brings it back |
| `ccwuji folder request <zone> <request> <path> --paths <path>... [--with <zone>\|<zone>/<request>]...` | Makes a request's folder, cut from the zone's branch, and shares the zone folder's build output into it (copy-on-write clones on macOS, a copy on Windows, nothing on Linux). With `--with`, cuts it from a merge of the zone with each partner: another zone, or one open request of a zone |
| `ccwuji folder release <request folder path>` | Takes a request off its partners and onto its own zone, for a landing set that ends or drops it |
| `ccwuji folder widen <folder path> <path>...`, `ccwuji folder narrow <folder path>` | Adds paths to a folder for a run without recording a need; sets it back to the paths its record asks for |
| `ccwuji folder remove <path> [--drop]` | Removes a joined and saved request folder, with its branch and its snapshot. With `--drop`, removes a request that will never join and keeps its work under `refs/wuji/dropped/` |
| `ccwuji folder attempts <n> <dir>`, `ccwuji folder keep <k>`, `ccwuji folder drop` | Several tries at one request side by side; keep one, or drop them all |

### Landing

Add `--actor <name>` except on `join --with`, which uses the request folder's actor.
One landing at a time. The origin branch (the main branch, in the examples above) only ever moves forward, and a
reviewed squash commit is never rewritten.

| Verb | What it does |
|---|---|
| `ccwuji squash <zone> [--message <text>]` | The zone's joined work as one commit on the current origin |
| `ccwuji squash <zone> --fix <request> [--message <text>]` | Makes the squash that is out again with one request's fix folded in; the request has joined the zone |
| `ccwuji squash <zone> --without <request> [--without <request>]... [--message <text>]` | The zone's joined work less the named requests, which are held back above the squash's source |
| `ccwuji squash <zone> --only <request> [--message <text>]` | One request's work alone as one commit on the current origin, under `refs/wuji/request-squash/<zone>/<request>`; the zone and its squash stay as they were. It lands and publishes as any squash. A request that needs zone work origin does not hold yet is a conflict (exit 1), nothing moved |
| `ccwuji withdraw <zone> [--only <request>]` | Takes back a zone's squash, or with `--only` one request's, before it lands |
| `ccwuji would-merge <commit or change ID> [--with <commit or change ID>]...` | Whether a squash would merge onto integration, without merging. With `--with`, each further squash merges onto the result of the one before, as successive landings would |
| `ccwuji rereview <reviewed commit> <new commit>` | Only what changed since a reviewed squash; says when the new squash carries the same patch |
| `ccwuji evidence add <name> <commit or change ID> [--detail <text>] [--file <path>]` | Records that a check passed on a commit (a review's approval, a test run), as a ref under `refs/wuji/evidence/`. Land, publish and publish-hotfix refuse until the repository's evidence rule holds |
| `ccwuji evidence list <commit or change ID>` | The evidence recorded for a commit, then each name the rule still needs. Reads only |
| `ccwuji land <commit> [--resolution <commit>]` | Moves integration to the squash, or to a merge of integration and the squash. With `--resolution`, a squash that conflicts lands on a commit that resolves only its conflicted files |
| `ccwuji commit-files <path>... [--message <text>]` | Commits the named files onto the zone from its zone folder, or onto integration inside a landing |
| `ccwuji back-out` | Puts integration back on origin after a failed test |
| `ccwuji publish [--no-push] [--catch-up]` | Pushes integration to the remote's origin, then moves the local origin. With `--no-push` it moves the local origin only. A remote behind the local origin or diverged from it is refused with nothing moved; `--catch-up` pushes a remote that is behind. It names each change that landed on a resolution |
| `ccwuji after-publish <zone> [--move <zone>]...` | Brings the published zone, and each zone named with `--move`, onto the new origin |
| `ccwuji join [--with <zone>\|<zone>/<request>]...` | Run by the harness in a request folder: joins the request with the partners it names, for a landing set |
| `ccwuji publish-hotfix <commit> [--no-push] [--catch-up]` | Publishes one fix whose only parent is origin's tip, proven by the rule's `hotfix` list, outside the landing; a landing in flight stays. `--catch-up` includes unpushed local origin commits when the remote is behind. `--no-push` moves only the local origin |
| `ccwuji promote <branch> <commit>` | Creates or fast-forwards an extra protected branch and pushes it. See [The guard](#the-guard) |
| `ccwuji after-publish --move <zone> [--move <zone>]...` | After a hotfix: brings each named zone onto the new origin |

### Upkeep

Add `--actor <name>` except on `stats` and `log`. On `log` it is an optional filter.
For `bisect`, put it before the `--` that introduces your command.

| Verb | What it does |
|---|---|
| `ccwuji log [--ref <full ref name>] [--actor <name>] [--key <operation key>]` | The operation log: every ref move Wuji makes, with who asked and why |
| `ccwuji stats [--zone <zone>] [--since <when>]` | Per zone: requests made, paths they needed from outside their own, and the paths needed most; then the tokens saved per repository and in total since `<when>` (`<n>d`, `<n>h` or `YYYY-MM-DD`; default `7d`). Runs outside a repository too, with the tokens saved alone. Reads only |
| `ccwuji restore <op id> <full ref name>...` | Sets refs back to their values as of an operation in the log |
| `ccwuji snapshot` | Saves a folder's state to a hidden ref, without a commit on its branch |
| `ccwuji overlap <zone>` | Which open requests of a zone change the same paths, before anyone joins |
| `ccwuji disk` | What each folder, the object store and the refs cost on disk, and which folders hold unsaved or unjoined work |
| `ccwuji sweep [--idle-days <n>] [--ref <full ref name>]...` | Deletes what finished requests and removed zones leave behind |
| `ccwuji backup`, `ccwuji restore-backup <host>` | Mirrors a machine's in-flight branches, snapshots and squashes to the remote, and brings them back |
| `ccwuji bisect <last pass> <failed> --timeout <seconds> -- <command>...` | Names the landing that broke a test, running your command at each step in a throwaway worktree, and the resolution it landed on, if any |

### Output and exit codes

Plain output says what happened, then where things stand; the last line of every verb is `next: <one step>`
(`--version` prints its one line only, and the guard hook prints nothing when it allows a move). A refusal says why and what to do, and most name who owns the thing in the
way. Add
`--json` to any verb for one JSON object on one line: `verb`, `ok`, `outcome`, `exit`, `next`, `lines`, `owner`,
then the verb's own fields.

| Exit code | Meaning |
|---|---|
| 0 | Done, or already done (a repeat of a finished command) |
| 1 | Conflict: the files are listed |
| 2 | Usage or configuration: the command line could not be read, the command ran outside a git repository, or the config or `guard.json` it needs is missing or cannot be read |
| 3 | Refused: the text says why and what to do; most name who owns the thing in the way |
| 4 | Busy: a lock is held or a ref moved mid-run. Repeat later or take the step the report names first |
| 5 | Failure: git or the disk failed. The report says what happened, and `next:` says what to do |

## git and ccwuji side by side

| You want to | With git | With ccwuji |
|---|---|---|
| Start a task in a folder of its own | `git worktree add`, `git sparse-checkout set`, then pick a branch name | `ccwuji folder request` |
| See where you stand | `git status`, `git diff`, `git log <zone>..` and reading all three | `ccwuji status` |
| Keep your work | `git add -A`, `git commit -m` | `ccwuji save "<sentence>"` |
| Bring your work into the shared line | `git fetch`, `git rebase`, re-test, `git merge --ff-only` | `ccwuji join` |
| Deal with a conflict | A rebase stopped halfway: fix, `git add`, `git rebase --continue`, or `--abort` and start over | `ccwuji resolve`, fix the files, `ccwuji resolve` |
| Take back the last step | `git reflog`, then `git reset` to the right entry | `ccwuji undo` |
| Find out what moved a branch, and who asked | `git reflog` on each ref, one machine at a time | `ccwuji log` |
| Make one change to review from many commits | `git merge --squash` or an interactive rebase | `ccwuji squash <zone>` |
| Check that a change will merge | A trial merge, then `git merge --abort` | `ccwuji would-merge <commit>` |
| Put a change on the main branch | `git merge`, test, `git push`, and hope nobody else pushed | `ccwuji land`, then `ccwuji publish` |
| Stop anyone pushing to the main branch by mistake | Server rules, or hooks written by hand | `ccwuji guard install` |
| Find the change that broke a test | `git bisect` over every commit | `ccwuji bisect`, over landings |

## Beside pull requests and CI

Wuji opens no pull requests and runs no CI. It keeps agents apart and decides nothing about what may land, so it
fits in front of the review and CI you have:

| Your flow | How Wuji fits |
|---|---|
| `main` takes changes only through reviewed pull requests | Give Wuji a branch of its own as its origin (`ccwuji init ... --origin agents`). `ccwuji publish` pushes to `agents`; open a pull request from `agents` into `main` as for any branch, and your CI and reviewers run on it as usual |
| CI runs on every push to a branch | Point it at the branch Wuji publishes to. Between `ccwuji land` and `ccwuji publish`, the landed change sits on the local `integration` branch: run your test command there, then publish when it passes or `ccwuji back-out` when it fails, as `land`'s `next:` line says |
| `main` requires signed commits | Set `commit.gpgSign` to true, with a signing key git can use without a prompt: Wuji then signs every commit it writes, with the key, format and program your git config names. A commit that cannot be signed is exit 5, `signing-failed`, with nothing committed and the signer's output printed |

A person reviewing one of Wuji's commits reads it as any other: its message names the zone and how many requests
it carries, and its `Wuji-` trailers name the change, the zone and the zone tip it squashes.

## Where the ideas come from

Wuji is a Rust program, and most of its ideas are borrowed:

- **[Jujutsu (jj)](https://github.com/jj-vcs/jj):** the operation log with undo and restore, change IDs that
  survive a rewrite, and work that is rebased for you when what it sits on moves.
- **Git worktrees and sparse checkout:** one small folder per task, holding only the files that task needs,
  all sharing one object store.
- **Merge queues:** one reviewed change lands at a time, is tested where it landed, and is published only when the
  tests pass.

## Related work

- **[Jujutsu (jj)](https://github.com/jj-vcs/jj)** is a version control system for people, compatible with git.
  Wuji takes its operation log, undo and change IDs from jj, and keeps git's own commands and storage underneath.
- **[git-branchless](https://github.com/arxanas/git-branchless)** adds undo, a commit graph view and fast rebases
  to git for one developer's work.
- **[Sapling](https://sapling-scm.com)** is a source control system built around stacks of commits, with a git
  mode.
- **[Graphite](https://graphite.dev)** manages stacked pull requests on a forge and merges them in order.

These are built for a person at a keyboard. Wuji is built for a harness running many agents at once: its unit is
the request folder, its interface is a handful of verbs that each say what to do next, and it leaves review and
testing to the caller.

## What is in this repository

| Path | What |
|---|---|
| `crates/cli` | The program: its verbs, arguments, output and exit codes |
| `crates/land`, `crates/join`, `crates/snapshot`, `crates/folders`, `crates/oplog`, `crates/gitio` | Landing and the guard; joins and conflicts; saves and snapshots; folders; the operation log and locks; the one place that runs git |
| `crates/testkit` | Throwaway repositories for tests |
| `docs/` | [`docs/README.md`](README.md), the map of the documents and the code |
| `Makefile`, `scripts/` | The build and test targets |

