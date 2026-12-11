<img src="docs/assets/wuji-hero.png" alt="Code Chi Wuji: many agents, one clean git history." width="100%">

<div align="center">

# Code Chi Wuji

### Version control built for teams of AI coding agents. Plain git underneath.

[code-chi.ai/wuji](https://code-chi.ai/wuji) · [First run](#first-run-in-two-minutes) ·
[What it needs and touches](#what-it-needs-and-what-it-touches) · [Get it](#1-get-it) · [First success in five minutes](#2-first-success-in-five-minutes-on-your-own-repository) ·
[When it fails](#3-when-it-fails) · [What we measured](#4-why-try-it-what-we-measured) ·
[MOOT](#wuji-and-moot-remembering-across-runs) · [Contributing](#5-contributing) · [Features](#features-in-depth) ·
[Commands](#commands) · [Many repositories](#using-wuji-across-many-repositories) ·
[Before 1.0](#before-10-what-holds-and-what-may-change) · [Documentation](#documentation)

</div>

Put several coding agents in one git repository and they collide. One commits on top of another's half-finished
edit. One rebases a branch a second agent is still working on. A merge stops halfway and leaves a tree nobody
understands. Someone pushes to the branch that was supposed to hold only proven code, and work is lost. Git has
every tool needed to keep agents apart, and every one of them is easy for an agent to get wrong.

Code Chi Wuji (`ccwuji`) is version control with those mistakes taken out. Each agent gets its own folder and its
own **request**: one piece of work. Finished requests are joined into their **zone**, the part of the repository
one group of agents owns. A zone's work becomes one change that can be reviewed, and that change lands on the main
branch one landing at a time, behind a guard that keeps the main branch clean. An agent needs seven verbs and never
types a git write command.

**It works with your tools right now.** The repository stays ordinary git. Every folder Wuji makes is a git
worktree, every save is a git commit, and every git tool, forge and CI system keeps working. Wuji runs `git` as a
program and keeps no store of its own: a person can read everything it writes with plain git.

**It saves your agents reading.** On the agent teams that build it, `ccwuji rereview` showed what changed since
a review in 444 tokens, where the `git diff` it stands in for ran to 7,625 (the median of 251 answers). See
[what we measured](#4-why-try-it-what-we-measured), and what it does not save.

[![release](https://img.shields.io/github/v/tag/codedaptive/wuji?label=release&color=success)](https://github.com/codedaptive/wuji/tags)
![platforms](https://img.shields.io/badge/platforms-macOS%20·%20Linux%20·%20Windows-blue)
![license](https://img.shields.io/badge/license-MIT-success)

## First run, in two minutes

Install, then run the example harness: two agents on a repository it makes in a new temporary folder. It touches
nothing else.

```bash
curl -fsSL https://raw.githubusercontent.com/codedaptive/wuji/main/install.sh | sh
curl -fsSLO https://raw.githubusercontent.com/codedaptive/wuji/main/docs/examples/two-agents.sh
sh two-agents.sh
```

Both agents change the same line of `src/app.txt`. The end of the output, from Wuji 0.9.4 on macOS (your folder
and commit IDs differ):

```console
conflicted: commit d2df261018935fbb5026f864ecda8f490474040a did not apply; the snapshot ref moved as the work was saved first; no other ref moved and the folder stays at the request tip
  src/app.txt
ccwuji resolve writes both sides into these files with markers; fix them, then run ccwuji resolve again
next: ccwuji resolve
...
joined: refs/heads/zone/app moved forward from 519a45975f9b529c57caf1e4f9cade1854e47d4c to e7693273cdb1f3918724db8e3c33226627f9b8e0
...
change xqzpzoxoupmtumtzryuylwzrvyutsmkv (commit 22964ede0476a8195b30fd6eb9d7ee707e4f2c0a) merges cleanly into integration
no ref moved and no commit was written
...
published 22964ede0476a8195b30fd6eb9d7ee707e4f2c0a: origin's main and the local main are at it
...
22964ed app: 2 requests
a9b2156 start
```

The second agent's conflict was written into its own folder, fixed there, and both requests reached `main` as one
commit. To remove it all: delete the folder named on the first line of the output (`working in ...`) and the
folder of empty lock files `ccvcslib-git-slots-<user id>` in the system's temporary folder, then
`curl -fsSL https://raw.githubusercontent.com/codedaptive/wuji/main/install.sh | sh -s -- --uninstall`.
[Getting started](#getting-started) runs the same cycle on a copy of your own repository, one step at a time.

## What it needs and what it touches

| | |
|---|---|
| **Tested on** | macOS: for 0.9.4, all 3,878 unit tests and the acceptance run (`make accept`) pass. Linux and Windows (arm64 and x86-64): built from the same code, and each release is built and started there; `install.sh` is checked on Linux. No test run is made on Linux or Windows |
| **Needs** | `git` 2.46 or newer on the path, with `user.name` and `user.email` set. Nothing else: no service, no daemon, no account |
| **Writes, in a repository** | Its state in the git folder (`.git/wuji/`), its branches (`zone/`, `req/`, `try/`) and hidden refs (`refs/wuji/`), the folders you ask it to make, and ordinary commits. The guard, if you install it, adds two hooks. [The full list, and how to remove each](#using-wuji-on-a-repository-you-care-about) |
| **Writes, outside** | The program where you install it (`install.sh`: `~/.ccwuji` and a link in `~/.local/bin`), a folder of empty lock files in the system's temporary folder (`ccvcslib-git-slots-<user id>`), and a tokens-saved record (`~/.local/state/ccwuji/savings.jsonl`): in 0.9.4 only when `CODETEAM_SESSION` is set, from 0.9.5 for every answer that carries one |
| **Network** | None of its own: it links no network library and sends no telemetry. git fetches from and pushes to the one remote you configure, in `publish`, `publish-hotfix`, `backup` and `restore-backup` only |
| **Records it keeps** | An operation log of every branch it moves (`.git/wuji/oplog.jsonl`), readable with `ccwuji log` or any text tool |
| **Not yet** | Commits Wuji writes are unsigned whatever `commit.gpgsign` says, so a remote that accepts only signed commits refuses its publish. Signing exactly when `git commit` would sign is planned for the release after 0.9.5 |

> **Before you install the guard:** run `git config --show-origin core.hooksPath`. If it names a folder from your
> global git config, give the repository its own hooks folder first (see [Many repositories](#using-wuji-across-many-repositories)),
> or the guard's hooks would run in every repository that shares that folder. In the release after 0.9.5,
> `ccwuji guard install` makes this check itself and refuses a shared folder.

## What it adds for agents

Each of these removes something that goes wrong when agents share a repository.

- **A folder per request, holding only what the request needs.** No agent ever works in another's tree, so nobody's
  half-finished edit ends up in somebody else's commit, and an agent reads only the files its work needs.
- **Saving with no staging and no branch names.** `ccwuji save "<sentence>"` keeps the work as a commit, and
  `ccwuji join` saves unsaved work first. A save takes only what belongs to the request: a file outside the
  request's paths, or one the save rule names (secrets such as `.env` and `*.pem`, build output such as `*.o`), is
  refused by name, with how to save it.
- **Conflicts written into the folder, not left in git's state.** A join that conflicts moves no branch and leaves
  the folder as it was. `ccwuji resolve` writes the conflicted files with markers; the agent fixes them and runs it
  again. There is never a half-done rebase to recover from.
- **One reviewed change per zone, checked before anything moves.** `ccwuji squash` makes a zone's joined work one
  commit. `ccwuji would-merge` says whether it would merge, without merging. `ccwuji land` and `ccwuji publish`
  then move it to the main branch, one landing at a time.
- **An operation log, with undo and restore.** Every branch Wuji moves is written down first: who asked, why, the
  old value and the new. An agent takes back its own last step with `ccwuji undo`; an operator sets a zone's
  branches and snapshots, or the integration branch, back with `ccwuji restore`. The main branch only moves forward.
- **Commands that are safe to repeat.** An agent that times out and tries again never does a thing twice: a repeat
  of a finished command says so and exits 0, and a run that was killed halfway is settled by the next one.
- **A guard on the branches that matter.** After `ccwuji guard install`, git itself refuses any move of the main
  and integration branches that did not come from a landing, with a message that says what to do instead.
- **Answers sized for a reader that pays per token.** Every answer ends with `next:`, the one step to take. An
  answer that replaces reading git output says how many tokens it saved.

## Getting started

One path, run end to end on macOS with Wuji 0.9.4: get the program, land a first change on a copy of a repository
you already have, know what each refusal asks of you, see what we measured, and build Wuji yourself.
[`AI_START_HERE.md`](AI_START_HERE.md) and [`llms.txt`](llms.txt) give the same path.

### 1. Get it

Wuji needs `git` 2.46 or newer on the path (`git --version`), with your name and email set as for any commit
(`git config --global user.name` and `user.email`). Releases are built for macOS, Linux and Windows, each on arm64
and x86-64. Pick one way to get the program.

**macOS and Linux, one line:**

```bash
curl -fsSL https://raw.githubusercontent.com/codedaptive/wuji/main/install.sh | sh
```

The script downloads the latest release for your system and checks it before it unpacks anything: the archive's
sha256 against the release's `checksums.txt`, and `checksums.txt` against its minisign signature (key
`BC4D1E6ABCB5B788`, the one in [`distribution/minisign.pub`](distribution/minisign.pub)). With no
[minisign](https://jedisct1.github.io/minisign/) installed, it fetches a pinned copy for the check. On macOS it
also checks that Codedaptive signed the program and that Gatekeeper accepts it. It puts the program in
`~/.ccwuji/bin`, links it into `~/.local/bin`, and says so if that folder is not on your path. Run it again to
upgrade; `| CCWUJI_VERSION=v0.9.4 sh` in place of `| sh` installs that version.

**Homebrew (macOS and Linux):**

```bash
brew install codedaptive/codechi/ccwuji
```

**Windows (PowerShell).** Download the installer, read it, then run it:

```powershell
[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
irm https://raw.githubusercontent.com/codedaptive/wuji/main/install.ps1 -OutFile install.ps1
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

The first line is for Windows PowerShell 5.1, which otherwise negotiates a protocol GitHub refuses. The installer
checks the release the same way, installs into `%LOCALAPPDATA%\ccwuji\bin` and adds that folder to your user path.

**By hand, on any system.** Each [release](https://github.com/codedaptive/wuji/releases) holds one archive per
system: `ccwuji-v0.9.4-macos-arm64.tar.gz`, `-macos-x86_64.tar.gz`, `-linux-arm64.tar.gz`, `-linux-x86_64.tar.gz`,
`-windows-arm64.zip` and `-windows-x64.zip`, each holding the program, `LICENSE` and `README.md`. Beside them are
`checksums.txt` and `checksums.txt.minisig`. Download your archive and those two files into one folder, then check
them (minisign comes from Homebrew, apt, dnf, pacman, winget or scoop):

```bash
minisign -Vm checksums.txt -P RWSIt7W8ah5NvMXMLQ3+T2flXrQ+J6xoDxDrL62I+8iEkR04YIAlXa12
shasum -a 256 -c --ignore-missing checksums.txt    # on Linux: sha256sum -c --ignore-missing checksums.txt
```

The first prints `Signature and comment signature verified`; the second prints your archive's name and `OK`. On
Windows, `(Get-FileHash .\ccwuji-v0.9.4-windows-x64.zip -Algorithm SHA256).Hash.ToLower()` must print the hash on
that archive's line of `checksums.txt`. Then unpack it (`tar -xzf <archive>`, or `Expand-Archive` on Windows) and
put `ccwuji` (`ccwuji.exe` on Windows) in a folder on your path.

**Check it:**

```console
$ ccwuji --version
ccwuji 0.9.4 a11382b93e8b
```

The line names the version and the commit it was built from.

**Remove it** the way you put it there:

| Installed with | Removed with |
|---|---|
| `install.sh` | `curl -fsSL https://raw.githubusercontent.com/codedaptive/wuji/main/install.sh \| sh -s -- --uninstall`: removes `~/.ccwuji` and the link in `~/.local/bin` |
| Homebrew | `brew uninstall ccwuji` |
| `install.ps1` | `powershell -ExecutionPolicy Bypass -File .\install.ps1 -Uninstall`: removes the program and its path entry |
| By hand | Delete the program you placed |
| `ccwuji install` (from source, step 5) | `ccwuji uninstall`: removes exactly what install placed, and nothing else |

What Wuji wrote into a repository stays there until you remove it; [Using Wuji on a repository you care
about](#using-wuji-on-a-repository-you-care-about) lists all of it and how.

**For agent harnesses (optional).** `ccwuji install --no-place` offers to add a Wuji skill file to the agent
harnesses it finds (Claude Code, Codex, Cursor), and leaves the program where it is. The program works without it.
`ccwuji uninstall` takes the skill files out again; run it before you remove the program, since the ways above
leave them.

| Flag | What it does |
|---|---|
| `-y` | Adds the skill to every harness found, with no prompts |
| `--target <harness>[,<harness>...]` | Adds it to the named harnesses only: `claude`, `codex`, `cursor` |
| `--location global\|local` | Puts the skill in your home folder (the default) or in the current project |
| `--no-place` | Leaves the program where it is and does only the rest |

### 2. First success in five minutes, on your own repository

Try Wuji on a copy of a repository you already have, so nothing reaches the clone you work in or the remote your
team pushes to: a bare copy of your repository stands in for the remote, and a clone of that copy is the
repository Wuji sets up. The commands are for a POSIX shell. On a copy of Wuji's own repository (about 4,400
files) the whole run below took about a minute, the two clones included.

```bash
mkdir wuji-try && cd wuji-try
git clone --bare <your repository> wuji-trial-origin.git    # a path or a URL
git clone --branch main wuji-trial-origin.git wuji-trial    # your main branch's name in place of main, here and below
cd wuji-trial
git branch integration main
ccwuji init --actor you --origin main --integration integration --remote origin \
            --zone trial=. --require-none
```

```console
wrote the Wuji config /home/you/wuji-try/wuji-trial/.git/wuji/config.json
next: ccwuji folder zone <zone> <path>
```

`ccwuji init` writes Wuji's config into the clone's git folder and nothing else. It names the branch that holds
proven code (`main`), the branch a landing is tested on (`integration`), the remote, and one zone, `trial`, that
covers the whole tree (`.`). `--require-none` lets work land with no evidence recorded, which suits a trial; a
team names the checks each landing needs with `--require-land` and `--require-publish`.

Make the zone's folder, then a folder for one request, as a harness does for each piece of work it hands an
agent:

```console
$ ccwuji folder zone trial ../trial-zone --actor you
the zone folder of zone trial is at /home/you/wuji-try/wuji-trial/../trial-zone
base a11382b93e8b27b2487ff804801abf5b97a30b41
cone .
next: make request folders with ccwuji folder request trial <request> <path> --paths <path>... --actor <name>

$ ccwuji folder request trial first ../first --paths . --actor you
the request folder of request first in zone trial is at /home/you/wuji-try/wuji-trial/../first
base a11382b93e8b27b2487ff804801abf5b97a30b41
cone .
build dir target not shared: the zone folder has none
next: start the request's agent in /home/you/wuji-try/wuji-trial/../first
```

Now be the agent. Inside the request folder there is no folder, branch or name to pass:

```console
$ cd ../first
$ ccwuji status
[ccwuji] tokens saved ≈ 0 (0%), estimate

request first in zone trial
no changed or untracked paths
everything is saved
the zone has no commits this request has not taken in
next: make your change, then ccwuji save

$ echo "my first Wuji request" > wuji-trial.txt
$ ccwuji save "try Wuji"
saved commit 92c37dc02f704a7887fe57e51a815dbeedc02f41 on the request's branch, change ID lmyxtykpmrlnopntkltnutvyxsztmmxl
added wuji-trial.txt
next: ccwuji join

$ ccwuji join
no unsaved work
joined: refs/heads/zone/trial moved forward from a11382b93e8b27b2487ff804801abf5b97a30b41 to 92c37dc02f704a7887fe57e51a815dbeedc02f41
next: wait for the zone's tests
```

Now be the harness that lands the zone's work: one squash, checked, landed on `integration`, published to `main`.
Pass `would-merge` and `land` the commit that `squash` printed:

```console
$ cd ../wuji-trial
$ ccwuji squash trial --actor you
squashed zone trial as change plzpkxkyxquxrstlpyzspvonyyopqlur: commit ba61b079efa037781fba6186c0bbdd673e4e96b5
it squashes zone tip 92c37dc02f704a7887fe57e51a815dbeedc02f41
requests: first
next: ccwuji would-merge ba61b079efa037781fba6186c0bbdd673e4e96b5 --actor <name>, then hand change plzpkxkyxquxrstlpyzspvonyyopqlur (commit ba61b079efa037781fba6186c0bbdd673e4e96b5) to review

$ ccwuji would-merge ba61b079efa037781fba6186c0bbdd673e4e96b5 --actor you
[ccwuji] tokens saved ≈ 64 (52%), estimate

change plzpkxkyxquxrstlpyzspvonyyopqlur (commit ba61b079efa037781fba6186c0bbdd673e4e96b5) merges cleanly into integration
no ref moved and no commit was written
next: ccwuji land ba61b079efa037781fba6186c0bbdd673e4e96b5 --actor <name>

$ ccwuji land ba61b079efa037781fba6186c0bbdd673e4e96b5 --actor you
landed change plzpkxkyxquxrstlpyzspvonyyopqlur (commit ba61b079efa037781fba6186c0bbdd673e4e96b5): integration is at ba61b079efa037781fba6186c0bbdd673e4e96b5
no integration folder to move
no evidence required by this repository's rule
next: run the integration tests on integration, then ccwuji publish --actor <name> when they pass, or ccwuji back-out --actor <name> when they fail

$ ccwuji publish --actor you
published ba61b079efa037781fba6186c0bbdd673e4e96b5: origin's main and the local main are at it
the landing state and the zone's squash ref are removed
no evidence required by this repository's rule
next: ccwuji after-publish trial --actor <name>
```

The request's work is published, so its folder goes. Then the zone moves onto the new `main`:

```console
$ ccwuji folder remove ../first --actor you
removed the request folder of request first in zone trial at /home/you/wuji-try/first, with its branch and its snapshot ref
next: nothing more for this request

$ ccwuji after-publish trial --actor you
zone trial moved from 92c37dc02f704a7887fe57e51a815dbeedc02f41 to ba61b079efa037781fba6186c0bbdd673e4e96b5
the zone folder /home/you/wuji-try/trial-zone is already at ba61b079efa037781fba6186c0bbdd673e4e96b5
next: nothing to do

$ git log --oneline -2 main
ba61b079 trial: 1 requests
a11382b9 Wuji 0.9.4
```

Your commit IDs, change IDs and paths differ, and so do the `tokens saved` figure (from 0.9.5 shown only when
[switched on](#tokens-saved)), the `build dir` line and the
last line of `git log`, your repository's own latest commit; every other line reads as above. `main` has one new
commit, on the bare copy too (`git -C ../wuji-trial-origin.git log --oneline -1 main`). Its message names the
request it carries, and plain git reads all of it. That commit is the squash commit, the one `squash` printed:
`land` put it on `integration` as it is, since nothing else had landed. When another landing has moved
`integration` first, `land` adds a landing commit on top, a merge named `land <change ID> (<zone>)`, and `main`
takes both. Read it with `git log` or `git show`.

Nothing is lost if `git status` in `wuji-trial` now shows your new file as a staged deletion. Wuji moved the
`main` branch and, on purpose, not the files of `wuji-trial`, which has `main` checked out: it never writes over a
checkout someone may be working in. `git status` compares those old files with the moved branch. To bring them up
to `main`, in this trial clone, which holds no edits of yours:

```bash
git restore --source=HEAD --staged --worktree -- :/    # git status then shows nothing to commit
```

That command replaces the checked-out files with `main`'s, so in a clone of your own run it only when `git status`
showed nothing else. A harness avoids the question by keeping its own clone off the branches Wuji moves
(`git switch --detach`).

That is the whole cycle: the harness makes a folder per request, the agent runs `status`, `save` and `join` inside
it, and the harness squashes, checks, lands and publishes. In a team, each zone covers the paths one group of
agents owns (`--zone api=src/api`), and each request folder holds only the paths its work needs
(`--paths src/api`). `ccwuji help operator` walks the harness's flow from init to publish and recovery.
[`docs/examples/two-agents.sh`](docs/examples/two-agents.sh), 31 lines, is a harness for two agents on one
repository. It drives all seven agent verbs, a conflict and its resolution included, then lands and publishes, in
a temporary folder of its own.

When you are done, delete the `wuji-try` folder. The repository you copied is unchanged.

### 3. When it fails

Every refusal says what happened and, on its last line, `next:`, the one step to take; most also name who owns the
fix. These are the ones a newcomer meets, as 0.9.4 prints them:

| What you see (its first line) | Exit | What to do |
|---|---|---|
| `command not found: ccwuji` or `ccwuji: command not found` (from your shell) | | The program's folder is not on your path. `install.sh` says which folder to add (`~/.local/bin`) |
| `git 2.45.2 found; ccwuji needs git 2.46 or newer` | 3 | Install git 2.46 or newer, then repeat |
| `git could not be run: Wuji runs only the first git on an absolute PATH entry, ...` | 3 | Install git 2.46 or newer and put its folder on your path, then repeat |
| `<folder> is in no git repository` | 2 | `cd` into the repository, then repeat |
| `unknown verb "<word>"` or `unknown folder sub-verb "<word>"` | 2 | A typo. The answer's `next:` prints the usage |
| `agent verbs take the actor from the folder record` | 2 | Leave `--actor` off the seven agent verbs: the folder says who you are |
| `there is no Wuji config at <path>` | 2 | Run `ccwuji init` in this repository (step 2) |
| `zone branch zone/<zone> does not exist` | 3 | From `ccwuji folder request`: the zone has no folder yet, so run `ccwuji folder zone <zone> <path> --actor <name>`, then repeat. From `ccwuji folder zone`: the repository has no local branch of the name `--origin` gives; make it (`git branch main origin/main`), then repeat |
| `<path> is in the way and is not a Wuji folder` | 3 | Something is already at that path: choose another |
| `<path> is not a Wuji folder: the worktree has no Wuji record` (from 0.9.5; 0.9.4 says `this directory is not in a Wuji folder`) | 3 | The agent verbs run inside a request folder: `cd` there, or ask the zone coordinator for a new request folder |
| `this is a zone folder (zone <zone>)` | 3 | The same: run it in a request folder |
| `refused: <path> (outside the request's paths)` or `refused: <path> (matches <pattern>)` | 3 | A save takes only the request's own paths, and never a file the save rule names, such as `.env`. `ccwuji need <path>` when the request needs the path, or `ccwuji save "<sentence>" --path <path>` to save it as it is |
| `git commit-tree ...: exit code 128: Author identity unknown` | 5 | git does not know who you are: `git config --global user.name "<name>"` and `git config --global user.email "<address>"`, then repeat |
| `conflicted: commit <commit> did not apply` | 1 | Another request changed the same lines. `ccwuji resolve` writes both sides into the files; fix them, then `ccwuji resolve` again ([shown below](#join-and-conflicts-fixed-in-the-folder)) |
| `"<word>" is not a full commit id (40 or 64 lowercase hex characters)` | 2 | Pass `ccwuji land` the whole commit ID that `ccwuji squash` printed |
| `refs/heads/integration does not exist` (from `would-merge`) | 3 | The integration branch is missing: `git branch integration main`, then repeat |
| `git could not read the integration branch integration` (from `land`) | 5 | The same missing branch, as `land` reports it in 0.9.4: `git branch integration main`, then repeat |
| `no evidence rule is set` | 3 | `ccwuji init` ran without a rule. Run it again with the same values and `--require-none --replace`, or name the checks with `--require-land` and `--require-publish` |
| `free disk <n> bytes is under the floor of <n> bytes` | 3 | Wuji makes no folder with less than 10 GB free, so that a team of agents each making folders and builds cannot fill the disk halfway through a run. The floor is per repository: set it with `--floor-bytes <n>` on `ccwuji init ... --replace` (`--floor-bytes 2000000000` for 2 GB), or free space |
| `the lock <path> is held by pid <n> on <host> ...` | 4 | Another ccwuji is working in this repository. Repeat the same command when it ends |
| `someone else moved origin's main to <commit>; nothing was published` | 3 | Someone pushed to the remote first. Land the squash again, then publish: `next:` gives both commands |
| `only Wuji moves refs/heads/main` (from git) | | The guard refused a direct move. Bring work in with `ccwuji join`, or land it |
| Anything with exit 5 | 5 | git or the disk failed. The answer says what happened, and `next:` what to do: usually the same command again |

Add `--json` to any command for the same answer as one JSON object: `outcome`, `exit`, `next` and the rest.

### 4. Why try it: what we measured

- **Your agents read less, where they would read a diff.** Wuji runs on Codedaptive's agent teams, the teams that
  build the Code Chi tools. From 8 to 10 December 2026, `ccwuji rereview` showed what changed since a review in
  444 tokens (the median of 251 answers), where the `git diff` it stands in for ran to 7,625. Source: ccwuji's own
  record of each answer, which counts the answer and the git output it replaces at four characters to a token;
  `--json` carries both counts, in characters, as `savings`.
- **Where it does not save reading.** `ccwuji would-merge` answered in 59 tokens (median of 480). The cheapest git
  check, `git merge-tree --write-tree --name-only <integration> <commit>`, answers the same question in fewer: a tree ID, about
  10 tokens, on a clean merge, and the tree ID, the conflicted paths and git's messages, about 35 tokens for one
  conflicted file, when it does not. `would-merge` spends its extra tokens naming the change, saying that no ref
  moved, and giving the next command. (Its record compares it with `git log -p`, which is what our agents read
  before; that is not the efficient check, so we no longer quote that figure.)
- **What we tested about kills.** `make accept` kills ccwuji with signal 9 at five points in the middle of a ref
  move: a join before its move and after it, a land before and after, and a publish between its push and its local
  move. At each of those five points, running the same command again finished the work exactly once, `git fsck` was
  clean, and no lock or unfinished operation was left behind. Its report for 0.9.4 (commit `a11382b9`) is PASS.
  Kills at other points are covered by the operation log's design ([below](#the-operation-log-undo-and-restore)),
  not by that test.
- **It is tested.** In a fresh clone of 0.9.4 on macOS, `make test` runs 3,878 unit tests, and all pass. The
  Linux and Windows programs are built from the same code; no test run is made on Linux or Windows.

#### Wuji and MOOT: remembering across runs

[MOOT](https://mootx01.ai) keeps what your agents learn from one session to the next. The teams that build Wuji run it
beside MOOT: an agent files what it learned in a session in MOOT, and Wuji's own records give it facts to file.
Every answer's `--json` names its `outcome`, `next` and `owner`, and `ccwuji log` names who moved each branch,
when and why, so a conflict met or a refusal understood in one session reaches the next. In 0.9.4 Wuji itself does
not call MOOT and needs nothing from it.

From 0.9.5, a MOOT-aware mode hands MOOT the events whose trend shows where a team's work keeps running into
trouble: conflicts, paused replays, resolves, collisions, recoveries after a kill, undos and refusals. It is off
unless asked: `ccwuji init --moot` turns it on for a repository (`--moot-off` turns it off), and `CCWUJI_MOOT=1` or
`0` overrides that for one run. For each such answer Wuji starts `mootx01 query write_journal` with one JSON record,
when `mootx01` is on the path, and never waits for it: the answer, its exit code and its `--json` are the same
bytes with the mode on or off, and with no `mootx01` nothing is started.

### 5. Contributing

Build and test Wuji from a fresh clone. You need a Rust toolchain with Cargo (Rust 1.95 or newer), git 2.46 or
newer, `make`, and network access for the first build, which fetches ccvcslib from GitHub:

```bash
git clone https://github.com/codedaptive/wuji.git
cd wuji
make check      # type-checks every crate and every test
make test       # the unit tests of every crate: 3,878 in 0.9.4, all passing
make accept     # builds the program and drives it through whole flows, kills included; ends "Result: PASS"
cargo build --release --locked -p cli
./target/release/ccwuji install    # copies the program to ~/.local/bin; ccwuji uninstall removes it
```

To send a change: open an issue first for anything large, branch from `develop`, keep one behaviour per pull
request with its tests, and open the pull request against `develop` with the output of the test commands you
ran. [`CONTRIBUTING.md`](CONTRIBUTING.md) has the layout of the code, the house rules for a file, the three
groups of tests and the lint rule.

## Using Wuji on a repository you care about

The trial in step 2 wrote inside `wuji-try`, and left a folder of empty files, `ccvcslib-git-slots-<user id>`, in
the system's temporary folder. In a repository you keep, Wuji writes into the repository's git folder, its branches
and refs, the folders you ask for, and the one remote you configure. This is what it writes, and how to remove it.
Before `ccwuji guard install`, read [Using Wuji across many repositories](#using-wuji-across-many-repositories):
a hooks folder shared between repositories needs one step first.

Two things a save never does. It never takes a file in a folder named `target`, `node_modules` or `.build`, at any
depth, or in a folder named with `--build-dir`, even when git tracks it; a repository that keeps tracked files
there cannot change them through Wuji. And it never signs: Wuji's commits are unsigned, whatever `commit.gpgsign`
says, so a remote that accepts only signed commits refuses the publish. Signing as `git commit` would is planned
for the release after 0.9.5.

**What Wuji writes:**

- In the repository's git folder (`git rev-parse --git-common-dir`):
  - `wuji/` holds Wuji's state: the config (`config.json`, written by `ccwuji init`), the operation log
    (`oplog.jsonl`), lock files (`locks/`), the guard's config (`guard.json`), the landing in flight
    (`landing.json`) and the record of each `ccwuji need` (`needs.jsonl`). It also holds the remembered resolutions
    (`resolutions/`), and a note for each removed folder whose files are not yet deleted (`set-aside/`).
  - Each folder Wuji makes has git's own worktree entry under `worktrees/`. Wuji locks that entry and adds its
    record, `wuji-folder.json`; `wuji-join.json` while a join is paused on a conflict; and, in a zone folder's
    entry, `wuji-zone-replay.json` while the zone's replay after a publish is paused on a conflict, and
    `wuji-commit-files-pending` while a `ccwuji commit-files` is unfinished.
  - The first time Wuji makes a folder sparse, git sets `extensions.worktreeConfig = true` in the repository's
    `config`, and each sparse folder's entry gets a `config.worktree`.
  - `ccwuji guard install` adds the hooks `reference-transaction` and `pre-push` to the hooks folder
    (`git rev-parse --git-path hooks`). Each is a two-line script that runs `ccwuji guard-hook`. With `--chain` it
    adds one more such script for each hook the repository has of its own.
- Branches `zone/<zone>`, `req/<zone>/<request>` and `try/<zone>/<request>/<k>`, and hidden refs under `refs/wuji/`
  (snapshots, squashes, evidence records, the kept work of dropped requests, replay records and fetched evidence).
  `ccwuji init` makes no branch: you make `integration`.
- The folders themselves, at the paths you give `ccwuji folder`. A folder being removed is first renamed beside
  itself (`.<name>.wuji-set-aside.<id>`) and deleted when the command ends; `ccwuji sweep` deletes any left behind.
- Commits: each save and squash is an ordinary commit, with `Wuji-` trailers in its message. A landing that cannot
  fast-forward adds a merge commit, `land <change ID> (<zone>)`, with no trailers. What lands on the main branch
  stays there, like any commit.
- On the one remote you configured: `ccwuji publish` and `ccwuji publish-hotfix` push the main branch with its
  evidence refs (`refs/wuji/evidence/...`), and `ccwuji backup` pushes `refs/wuji-backup/<host>/...`.
- Outside any repository: the files `ccwuji install` placed, which it lists, and its record of them,
  `~/.local/state/ccwuji/install.json`. Wuji also leaves a folder of empty files, `ccvcslib-git-slots-<user id>`,
  in the system's temporary folder, and writes `~/.local/state/ccwuji/savings.jsonl` when the `CODETEAM_SESSION`
  variable is set and not empty; from 0.9.5, one line for every answer that carries savings, whatever the switch.

**Removing it**, in this order:

1. **The guard first.** Delete the hook files whose last line starts `exec ccwuji guard-hook` from the hooks folder
   (`git rev-parse --git-path hooks`). While they are there, git runs `ccwuji` on every ref update and refuses the
   update once `ccwuji` or the `wuji/` folder is gone. If you installed with `--chain`, point `core.hooksPath` back
   at your own hooks.
2. **The folders.** For each folder `git worktree list` shows on a `zone/`, `req/` or `try/` branch, run
   `git worktree unlock <path>`, then `git worktree remove <path>`. git refuses a folder with uncommitted changes,
   so look before you add `--force`. Then run `git worktree prune`.
3. **The branches and hidden refs.** `git for-each-ref refs/heads/zone/ refs/heads/req/ refs/heads/try/ refs/wuji/`
   lists them. A `req/` branch holds work that has not joined its zone. Delete each with `git update-ref -d <ref>`.
4. **Wuji's state:** delete the `wuji/` folder in the git folder.
5. **The worktree setting:** run `git config --unset extensions.worktreeConfig`, if it was not set before Wuji and
   no worktree is sparse any more.
6. **The remote:** `git ls-remote <remote> 'refs/wuji/*' 'refs/wuji-backup/*'` lists what Wuji pushed; delete each
   ref with `git push <remote> --delete <ref>`.
7. **The program:** the way you installed it ([step 1](#1-get-it)).

## Using Wuji across many repositories

One `ccwuji` serves every repository on the machine, and each repository keeps its own Wuji: the config, the
operation log, the locks and the folder records live in that repository's git folder. `ccwuji init` runs once per
repository, and nothing Wuji does in one repository reaches another. What the machine shares is the program, the
skill files `ccwuji install` placed, `~/.config/ccwuji/config.json` (the tokens-saved line) and the files listed
under "Outside any repository" above.

**Give each guarded repository a hooks folder of its own.** `ccwuji guard install` writes its two hooks into the
hooks folder git uses for the repository. Run `git config --show-origin core.hooksPath` first. If it names a folder
set in your global or system git config, that folder is shared by every repository that uses the setting, and the
guard's hooks would run in all of them: where Wuji is not set up they fail, and git then refuses even `git init` and
commits there. Set this repository's own hooks folder first, in this repository only:

```bash
git config core.hooksPath "$(git rev-parse --path-format=absolute --git-common-dir)/hooks"
ccwuji guard install --actor you
```

The guard's hooks then go into the repository's own folder, and the shared folder and every other repository are
left as they were. To keep running the shared folder's hooks in this repository, name it as the chain:
`ccwuji guard install --chain <shared folder> --actor you`. The guard runs each of its hooks after it allows a
move, and refuses moves of the main and integration branches as before.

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
| `main` requires signed commits | Not yet: Wuji's commits are unsigned until the release after 0.9.5. Publish to a branch that does not require signing, and merge the pull request from it with a merge your forge signs |

A person reviewing one of Wuji's commits reads it as any other: its message names the zone and how many requests
it carries, and its `Wuji-` trailers name the change, the zone and the zone tip it squashes.

## Features in depth

The terminal output below is from Wuji 0.9.4, in a scratch repository with two zones, `api` (`src/api`) and `web`
(`src/web`), and two requests, `greeting` and `farewell`, that both change `src/api/greet.rs`.

### A folder per request

A request folder is a git worktree with sparse paths: it holds the request's own paths and the files at the top of
the repository, and nothing else. `ccwuji folder request` cuts it from the zone's branch and shares the zone
folder's build output into it as copy-on-write clones, so a new folder does not start with a cold build. That is
on macOS (APFS), and never a byte copy there. Windows has no copy-on-write clone, so the build output is copied
and takes its full size on disk; on Linux nothing is shared, and the command says so. When the
work turns out to need a file from elsewhere, `ccwuji need <path>` adds it and records that the request reached
outside its own paths.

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
the squash is made again:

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
In 0.9.4 two verbs record a key you pass with `--key`: `ccwuji restore`, and `ccwuji commit-files` in a zone
folder. The other verbs record keys of their own, and use yours only to name who holds the lock.

### The guard

After `ccwuji guard install`, only Wuji moves the integration and main branches. A direct move is refused by git
itself, with the reason and the way forward:

```console
$ git update-ref refs/heads/main HEAD~1
only Wuji moves refs/heads/main
owner: the landing surface: ccwuji land and ccwuji publish
next: bring your work in with `ccwuji join`, or ask for a landing
fatal: in 'prepared' phase, update aborted by the reference-transaction hook
```

The guard is two git hooks. It stops accidents, not someone who sets out to work around it, and it never
overwrites a hook it did not write. [`SECURITY.md`](SECURITY.md) says what it protects and what it does not.

### Tokens saved

An agent pays for every line of git output it reads. Where one Wuji answer replaces reading git's, the answer
opens with an estimate of what was saved, and `--json` carries the counts behind it:

```console
$ ccwuji would-merge 84f12ecec15e3f6deaa1a1ae67bf927b5ca3b2fa --actor harness
[ccwuji] tokens saved ≈ 139 (70%), estimate

change mxymuxnuywzrrnvwppkxoyxnlstyrxuz (commit 84f12ecec15e3f6deaa1a1ae67bf927b5ca3b2fa) merges cleanly into integration
no ref moved and no commit was written
next: ccwuji land 84f12ecec15e3f6deaa1a1ae67bf927b5ca3b2fa --actor <name>
```

The number is an upper bound: it counts as if all of the git output the answer replaces would have been read. On a
scratch repository it is small; on a real one it is the difference [measured above](#4-why-try-it-what-we-measured).
`{"savings_line": false}` in `~/.config/ccwuji/config.json` turns the line off (`ccwuji help` says where else it
is read from), and `--json` keeps the counts.

From 0.9.5 the line is off unless switched on, and the examples on this page show it as if it were. The first
switch that answers decides: `CCWUJI_TOKENS_SAVED=1` or `0` for the run, then `"savings_line": true` or `false` in
`~/.config/ccwuji/config.json`, then `CODETEAM_SESSION` set. `--json` always keeps the counts, every answer that
carries one is recorded in `~/.local/state/ccwuji/savings.jsonl` whatever the switch says, and
`ccwuji stats --since <when>` sums that record per repository and in total.

## Commands

`ccwuji help` lists every verb with one line each, and the exit codes. `ccwuji help <verb>` and
`ccwuji <verb> --help` show one verb's usage; `ccwuji help operator` shows the harness's flow, from init to publish
and recovery. When this page and the program disagree, the program is right.

### The seven verbs an agent uses

Run inside a request folder Wuji made. They take no folder, zone or request argument: the folder you are in says
who you are. Each prints where things stand, with the next step as its last line, and each is safe to repeat.

| Verb | What it does |
|---|---|
| `ccwuji status` | Where the folder is, what has changed, whether the zone has moved, any conflict. It reads only. From 0.9.5 it names the changed paths under `target`, `node_modules`, `.build` or a configured build folder as `left out of the snapshot by rule, never saved` (`left_out` in `--json`), and its saved line reads `everything else is saved` |
| `ccwuji save "<sentence>" [--path <path>]...` | Keeps the work as a commit, with the one-line sentence as its subject. No staging and no branch names. With `--path`, only the named paths are committed (a folder covers what is under it, and `.` the whole tree), the rest stays unsaved, and a file the save rules leave out is saved when named |
| `ccwuji absorb` | Folds the folder's unsaved fixes into the request's own commits that last touched those lines. What has no single home is left unsaved and named. Refused in an attempt folder |
| `ccwuji join` | Joins the request to its zone, saving any unsaved work first. If the zone has moved, it rebases the request onto the zone and stops there, so the tests can run again; the next `ccwuji join` joins |
| `ccwuji resolve` | Puts the conflicted files in the folder with markers; run it again once they are fixed |
| `ccwuji need <path>` | Adds a path to the folder. A path outside the request's own paths is recorded as a gap |
| `ccwuji undo` | Takes back the agent's own last save, or the last rebase or resolve step of a join, in its own folder |

### Setting up a repository

For the harness or person that runs the team. Every one takes `--actor <name>`.

| Verb | What it does |
|---|---|
| `ccwuji init --origin <branch> --integration <branch> --remote <name> [--zone <zone>=[<path>[,<path>...]]]...` | Writes the config and nothing else: it makes no branch and contacts no remote. `--zone <zone>=` with nothing after `=` gives the zone no paths (its folder holds the top-level files only); `.` is the whole tree (`--zone app=.`). `--root-file`, `--build-dir`, `--floor-bytes` and `--replace` set the rest. `--cap-bytes <n>` sets the largest new file a save takes (5,242,880 bytes unless set); a larger one is named and left unsaved. Repeatable `--formatter <word>` gives the formatter's command one word at a time, and needs `--formatter-timeout <seconds>`. Repeatable `--save-refuse <pattern>` replaces the list of files a save refuses, and `--save-refuse-none` empties it. The evidence rule comes from repeatable `--require-land <item>`, `--require-publish <item>` and `--require-hotfix <item>`, or `--require-none`; an item is one name or names joined by `|`, and holds when any one of them is recorded. Repeatable `--receipts <pattern>` names the receipt files a tool rewrites after every run (`--receipts 'validation/jin/**'` for ccjin's); a conflict on one settles to the side the work moves onto. `--receipts-none` empties the list. From 0.9.5, `--moot` writes `moot: true` (the [MOOT-aware mode](#wuji-and-moot-remembering-across-runs)) and `--moot-off` writes `moot: false`; given together they are refused, exit 2, and a repeat with neither leaves the key as it was |
| `ccwuji guard install [--chain <hooks folder>]`, `ccwuji guard status` | Adds the guard's two git hooks; says whether the guard is in place. With `--chain`, the guard runs the repository's own hooks from that folder after it allows a move, so a repository with hooks of its own keeps them |
| `ccwuji folder zone <zone> <path> [--start <commit>]` | Makes or refills a zone's folder |
| `ccwuji folder refresh <zone folder path> [--with <zone>]...` | Brings a zone folder to the zone branch's tip, so a zone's tests can run between publishes. With `--with`, puts it on a merge of the zone with each named partner zone for one run; a plain refresh brings it back |
| `ccwuji folder request <zone> <request> <path> --paths <path>... [--with <zone>\|<zone>/<request>]...` | Makes a request's folder, cut from the zone's branch, and shares the zone folder's build output into it (copy-on-write clones on macOS, a copy on Windows, nothing on Linux). With `--with`, cuts it from a merge of the zone with each partner: another zone, or one open request of a zone |
| `ccwuji folder release <request folder path>` | Takes a request off its partners and onto its own zone, for a landing set that ends or drops it |
| `ccwuji folder widen <folder path> <path>...`, `ccwuji folder narrow <folder path>` | Adds paths to a folder for a run without recording a need; sets it back to the paths its record asks for |
| `ccwuji folder remove <path> [--drop]` | Removes a joined and saved request folder, with its branch and its snapshot. With `--drop`, removes a request that will never join and keeps its work under `refs/wuji/dropped/` |
| `ccwuji folder attempts <n> <dir>`, `ccwuji folder keep <k>`, `ccwuji folder drop` | Several tries at one request side by side; keep one, or drop them all |

### Landing

One landing at a time. The origin branch (the main branch, in the examples above) only ever moves forward, and a
reviewed squash commit is never rewritten.

| Verb | What it does |
|---|---|
| `ccwuji squash <zone> [--message <text>]` | The zone's joined work as one commit on the current origin |
| `ccwuji squash <zone> --fix <request> [--message <text>]` | Makes the squash that is out again with one request's fix folded in; the request has joined the zone |
| `ccwuji squash <zone> --without <request>... [--message <text>]` | The zone's joined work less the named requests, which are held back above the squash's source |
| `ccwuji withdraw <zone>` | Takes back a zone's squash before it lands |
| `ccwuji would-merge <commit or change ID> [--with <commit or change ID>]...` | Whether a squash would merge onto integration, without merging. With `--with`, each further squash merges onto the result of the one before, as successive landings would |
| `ccwuji rereview <reviewed commit> <new commit>` | Only what changed since a reviewed squash; says when the new squash carries the same patch |
| `ccwuji evidence add <name> <commit or change ID> [--detail <text>] [--file <path>]` | Records that a check passed on a commit (a review's approval, a test run), as a ref under `refs/wuji/evidence/`. Land, publish and publish-hotfix refuse until the repository's evidence rule holds |
| `ccwuji evidence list <commit or change ID>` | The evidence recorded for a commit, then each name the rule still needs. Reads only |
| `ccwuji land <commit> [--resolution <commit>]` | Moves integration to the squash, or to a merge of integration and the squash. With `--resolution`, a squash that conflicts lands on a commit that resolves only its conflicted files |
| `ccwuji commit-files <path>... [--message <text>]` | Commits the named files onto the zone from its zone folder, or onto integration inside a landing |
| `ccwuji back-out` | Puts integration back on origin after a failed test |
| `ccwuji publish [--no-push] [--catch-up]` | Pushes integration to the remote's origin, then moves the local origin. With `--no-push` it moves the local origin only. A remote behind the local origin or diverged from it is refused with nothing moved; `--catch-up` pushes a remote that is behind. It names each change that landed on a resolution |
| `ccwuji after-publish <zone> [--move <zone>]...` | Brings the published zone, and each zone named with `--move`, onto the new origin |
| `ccwuji join --with <zone>\|<zone>/<request>...` | Run by the harness in a request folder: joins the request with the partners it names, for a landing set |
| `ccwuji publish-hotfix <commit> [--no-push] [--catch-up]` | Publishes one fix whose only parent is origin's tip, proven by the rule's `hotfix` list, outside the landing; a landing in flight stays |
| `ccwuji after-publish --move <zone>...` | After a hotfix: brings each named zone onto the new origin |

### Upkeep

| Verb | What it does |
|---|---|
| `ccwuji log [--ref <full ref name>] [--actor <name>] [--key <operation key>]` | The operation log: every ref move Wuji makes, with who asked and why |
| `ccwuji stats [--zone <zone>] [--since <when>]` | Per zone: requests made, paths they needed from outside their own, and the paths needed most. From 0.9.5 also the tokens saved per repository and in total since `<when>` (`<n>d`, `<n>h` or `YYYY-MM-DD`; default `7d`), and it runs outside a repository too. Reads only |
| `ccwuji restore <op id> <full ref name>...` | Sets refs back to their values as of an operation in the log |
| `ccwuji snapshot` | Saves a folder's state to a hidden ref, without a commit on its branch |
| `ccwuji overlap <zone>` | Which open requests of a zone change the same paths, before anyone joins |
| `ccwuji disk` | What each folder, the object store and the refs cost on disk, and which folders hold unsaved or unjoined work |
| `ccwuji sweep [--idle-days <n>] [--ref <full ref name>]...` | Deletes what finished requests and removed zones leave behind |
| `ccwuji backup`, `ccwuji restore-backup <host>` | Mirrors a machine's in-flight branches, snapshots and squashes to the remote, and brings them back |
| `ccwuji bisect <last pass> <failed> --timeout <seconds> -- <command>...` | Names the landing that broke a test, running your command at each step in a throwaway worktree, and the resolution it landed on, if any |

### Output and exit codes

Plain output says what happened, then where things stand; the last line of every verb is `next: <one step>`
(`--version` prints its one line only). A refusal says why and what to do, and most name who owns the thing in the
way. Add
`--json` to any verb for one JSON object on one line: `verb`, `ok`, `outcome`, `exit`, `next`, `lines`, `owner`,
then the verb's own fields.

| Exit code | Meaning |
|---|---|
| 0 | Done, or already done (a repeat of a finished command) |
| 1 | Conflict: the files are listed |
| 2 | Usage or configuration: the command line could not be read, the command ran outside a git repository, or the config it needs is missing or cannot be read |
| 3 | Refused: the text says why and what to do; most name who owns the thing in the way |
| 4 | Busy: a lock is held, a branch or snapshot ref moved while `ccwuji save` or `ccwuji snapshot` ran, or a landing is in flight; repeat later, or finish the landing first |
| 5 | Failure: git or the disk failed. The report says what happened, and `next:` says what to do |

## Before 1.0: what holds and what may change

This page describes Wuji 0.9.4. Each release does what its documents and `ccwuji help` say, and the program is
built and tested to the spec in [`docs/spec/`](docs/spec/). None of the interfaces below is frozen before 1.0: any
release may change them, and [`CHANGELOG.md`](CHANGELOG.md) says what each version changed.

Whatever a later version changes, what Wuji has already written stays readable with plain git. Its commits,
branches and refs are git's own, and the files it keeps have fixed names, listed under
[what Wuji writes](#using-wuji-on-a-repository-you-care-about). Removing Wuji, as that section shows, leaves a
plain git repository.

| | What holds in 0.9 | What may change before 1.0 |
|---|---|---|
| Commands | The verbs and flags `ccwuji help` lists. The seven agent verbs take no folder, zone or request argument. Every answer ends with `next:`, the one step to take, and a repeat of a finished command says so and exits 0 | Verbs and flags may be added, renamed or removed. The wording of the answer lines and of `next:` changes between releases: act on `next:` and on `--json`, not on the words of the other lines |
| Exit codes | 0 done, 1 conflict, 2 usage or configuration, 3 refused, 4 busy, 5 failure, the same for every verb | The numbers were changed once, in 0.4.0, and have held since. 0.9 does not promise they stay |
| `--json` | One object on one line: `verb`, `ok`, `outcome`, `exit`, `next`, `lines`, `owner`, then the verb's own fields, with full commit IDs and change IDs | Verbs gain fields and outcomes as they gain behaviour (0.9.3 gave publish `found` and `expected`), and a field's name or shape may change. Read the fields you need by name |
| On-disk formats | The config, the operation log, the folder records, the landing file and the refs are where [what Wuji writes](#using-wuji-on-a-repository-you-care-about) says | Any of them may change. In 0.4.0 Wuji renamed its state folder, its refs and its trailers, and the first command to open an older repository moved the state folder, the guard's hooks and the refs itself. Commits made before keep their old trailers, which Wuji still reads. Keys added later, such as the config's `receipts` and the operation log's `values`, read as absent in files written before them. A config from before the evidence rule has none, so land and publish refuse until `ccwuji init ... --replace` adds one. 0.9 does not promise that a later change is moved for you |

## What Wuji is not

- **Not a replacement for git.** It keeps no store of its own. Branches, commits and worktrees are git's, and a
  person can read all of them with plain git.
- **Not a harness.** It starts no agents, assigns no work and sends no messages. The caller does that.
- **Not a test runner or a reviewer.** It does not decide what may land. The caller decides, and Wuji moves the
  commits. (`ccwuji bisect` runs the test command you hand it.)
- **Not a hosting or pull-request tool** ([how it sits beside them](#beside-pull-requests-and-ci)). The only network use is git's own fetch, push and ls-remote against the
  one remote you configure.
- **Not a security boundary.** The guard stops accidental moves of the protected branches, not someone who sets
  out to work around it. See [`SECURITY.md`](SECURITY.md).

## Part of Code Chi, works with MOOT

Wuji is one of the [Code Chi](https://code-chi.ai) tools for teams of coding agents. Each installs and runs without
the others. Code Chi Dan is the one that puts them together: on a Dan team, every change goes through four of them. Wuji works beside [MOOT](https://mootx01.ai), the memory layer for coding agents: MOOT keeps what your agents learn from one session to the next. From 0.9.5, a MOOT-aware mode (`ccwuji init --moot`) files Wuji's collisions, conflicts and recoveries in MOOT so a team can see its trends.

| Tool | Program | Its job |
|---|---|---|
| [Code Chi Ting](https://github.com/codedaptive/ting) | `ccting` | Reads the code and graphs it |
| [Code Chi Tao](https://github.com/codedaptive/tao) | `cctao` | Checks the code for lint against standards |
| [Code Chi Jin](https://github.com/codedaptive/jin) | `ccjin` | Proves the code via tests and receipts |
| **Code Chi Wuji** | `ccwuji` | Keeps agents apart and lands their work in plain git |
| [Code Chi Xiu](https://github.com/codedaptive/xiu) | `ccxiu` | Changes code by name |
| [Code Chi Dan](https://github.com/codedaptive/dan) | `ccdan` | Runs a standing team of agents |
| [ccvcslib](https://github.com/codedaptive/ccvcslib) | a library | The git library |
| [MOOT](https://github.com/codedaptive/mootx01-ce) | `mootx01` | The memory layer for coding agents |

Wuji is built on `ccvcslib`. It needs none of the other tools and calls none of them. It holds no opinion about the
code it moves, beyond running
the formatter you configure over the changed files when it saves, joins and snapshots.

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
| `docs/` | [`docs/README.md`](docs/README.md), the map of the documents and the code |
| `Makefile`, `scripts/` | The build and test targets |

## Documentation

- [`docs/README.md`](docs/README.md): where each topic is documented, and where each part of the code lives.
- [`AI_START_HERE.md`](AI_START_HERE.md) and [`llms.txt`](llms.txt): for AI readers.
- [`CONTRIBUTING.md`](CONTRIBUTING.md): how to build, test and send a change.
- [`CHANGELOG.md`](CHANGELOG.md): what each version does.

## Security

Wuji moves the branches that hold a team's proven code. [`SECURITY.md`](SECURITY.md) says what it does to stay
safe, what it does not defend against, and how to report a vulnerability privately.

## License

MIT; see [`LICENSE`](LICENSE).
