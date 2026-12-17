<img src="docs/assets/wuji-hero.png" alt="Code Chi Wuji: many agents, one clean git history." width="100%">

<div align="center">

# Code Chi Wuji

### Version control built for teams of AI coding agents. Plain git underneath.

[code-chi.ai/wuji](https://code-chi.ai/wuji) · [First run](#first-run-in-two-minutes) ·
[What it needs and touches](#what-it-needs-and-what-it-touches) · [From Claude Code or Codex](#from-claude-code-or-codex) ·
[Get it](#1-get-it) · [First success in five minutes](#2-first-success-in-five-minutes-on-your-own-repository) ·
[When it fails](#3-when-it-fails) · [What we measured](#4-why-try-it-what-we-measured) ·
[Removing it](#using-wuji-on-a-repository-you-care-about) · [Reference](docs/reference.md) ·
[Before 1.0](#before-10-what-holds-and-what-may-change)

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
program, and its state lives in `.git/wuji` as text files any text tool reads; plain git reads every ref it moves.

**It saves your agents reading.** On the agent teams that build it, `ccwuji rereview` showed what changed since
a review in 444 tokens, where the `git diff` it stands in for ran to 7,625 (the median of 251 answers), as measured on our own team. See
[what we measured](#4-why-try-it-what-we-measured), and what it does not save.

[![release](https://img.shields.io/github/v/tag/codedaptive/wuji?label=release&color=success)](https://github.com/codedaptive/wuji/tags)
![platforms](https://img.shields.io/badge/platforms-macOS%20|%20Linux%20|%20Windows-blue)
![license](https://img.shields.io/badge/license-MIT-success)

## First run, in two minutes

Install, then run the example harness: two agents on a repository it makes in a new temporary folder. It touches
nothing else.

```bash
curl -fsSL https://raw.githubusercontent.com/codedaptive/wuji/main/install.sh | sh
curl -fsSLO https://raw.githubusercontent.com/codedaptive/wuji/main/docs/examples/two-agents.sh
sh two-agents.sh
```

Both agents change the same line of `src/app.txt`. The end of the output, from Wuji 0.9.4 (your folder and
commit IDs differ):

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

**Measure it on your own repository:** give your agent [the test recipe](https://code-chi.ai/try). It works in a scratch clone, never pushes, and reports measured bytes and time against the plain tools.

## What it needs and what it touches

| | |
|---|---|
| **Platforms** | macOS, Linux and Windows, each on arm64 and x86-64 |
| **Needs** | `git` 2.46 or newer on the path, with `user.name` and `user.email` set. Nothing else: no service, no daemon, no account |
| **Writes, in a repository** | Its state in the git folder (`.git/wuji/`), its branches (`zone/`, `req/`, `try/`) and hidden refs (`refs/wuji/`), the folders you ask it to make, and ordinary commits. The guard, if you install it, adds two hooks. [The full list, and how to remove each](#using-wuji-on-a-repository-you-care-about) |
| **Writes, outside** | The program where you install it (`install.sh`: `~/.ccwuji` and a link in `~/.local/bin`), a folder of empty lock files in the system's temporary folder (`ccvcslib-git-slots-<user id>`), and a tokens-saved record (`~/.local/state/ccwuji/savings.jsonl`) for every answer that carries one |
| **Network** | None of its own: it links no network library and sends no telemetry. git fetches from and pushes to the one remote you configure, in `publish`, `publish-hotfix`, `backup` and `restore-backup` only |
| **Disk** | It makes no folder while the disk has less than 10 GB free, so that a team of agents, each making a folder and a build, cannot fill the disk halfway through a run. It is a setting per repository: `ccwuji init ... --floor-bytes <n> --replace` |
| **Records it keeps** | An operation log of every branch it moves (`.git/wuji/oplog.jsonl`), readable with `ccwuji log` or any text tool |
| **Signing** | Commits Wuji writes are signed when `commit.gpgSign` is true, with the key, format and program your git config names. A commit that cannot be signed is exit 5, `signing-failed`, with nothing committed |

> **Before you install the guard:** run `git config --show-origin core.hooksPath`. If it names a folder from your
> global git config, give the repository its own hooks folder first (see [Many repositories](#using-wuji-across-many-repositories)),
> or the guard's hooks would run in every repository that shares that folder, and git would then refuse even
> `git init` there. `ccwuji guard install` refuses a folder shared through the global or system config, and
> `ccwuji guard status` and `ccwuji init` say so.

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
  then move it to the main branch, one landing at a time. `ccwuji squash <zone> --only <request>` squashes one
  request alone, so it can land without the rest of its zone, and `ccwuji withdraw <zone> --only <request>` takes
  it back.
- **An operation log, with undo and restore.** Every branch Wuji moves is written down first: who asked, why, the
  old value and the new. An agent takes back its own last step with `ccwuji undo`; an operator sets a zone's
  branches and snapshots, or the integration branch, back with `ccwuji restore`. The main branch only moves forward.
- **Commands that are safe to repeat.** An agent that times out and tries again never does a thing twice: a repeat
  of a finished command says so and exits 0, and a run that was killed halfway is settled by the next one.
- **A guard on the branches that matter.** After `ccwuji guard install`, git itself refuses any move of the main
  and integration branches that did not come from a landing, with a message that says what to do instead.
- **Answers sized for a reader that pays per token.** Every answer ends with `next:`, the one step to take. An
  answer that replaces reading git output can say how many tokens it saved.

## From Claude Code or Codex

Wuji starts no agents. Your harness, or you, makes one folder per task and starts the agent inside it; the agent
then needs only the seven verbs, which the skill file tells it.

1. **Once per machine,** give the agents the skill: `ccwuji install --no-place --target claude,codex -y`. It adds
   `SKILL.md` under `~/.claude/skills/ccwuji/` and `~/.agents/skills/ccwuji/` and leaves the program where it is.
   Both `~/.claude` and `~/.codex` must exist: a `--target` harness whose folder is missing is refused (exit 3) and
   nothing is written, so leave it out of `--target`.
   The skill says: run `ccwuji status`, make the change, `ccwuji save "<what it does>"`, `ccwuji join`, and on a
   conflict `ccwuji resolve`, fix the markers, `ccwuji resolve` again. It also tells the agent never to type a git
   write command.
2. **For each task,** make its folder and start the agent there:

   ```bash
   ccwuji folder request api add-retry ../add-retry --paths src/api --actor harness
   cd ../add-retry

   # Claude Code, without a prompt per command:
   claude -p "Add a retry to the HTTP client in src/api. Save and join your work with ccwuji." \
          --allowedTools "Bash(ccwuji:*)" "Edit" "Read"
   # or Codex:
   codex exec "Add a retry to the HTTP client in src/api. Save and join your work with ccwuji."
   ```

   Several agents run at once this way, each in its own folder. None can touch another's tree, and the only
   shared branch an agent moves is its zone's, `zone/<zone>`, when `ccwuji join` joins its work there; `ccwuji join`
   refuses what does not fit and says why.
3. **When the agents are done,** the harness runs the zone's tests in the zone folder, then
   `ccwuji squash`, `ccwuji would-merge`, `ccwuji land`, your integration tests, and `ccwuji publish`, as in
   [step 2](#2-first-success-in-five-minutes-on-your-own-repository).

The agent's commands, their output and `next:` are the same whichever harness starts it. `ccwuji uninstall` takes
the skill files out again.

## Getting started

One path, with Wuji 1.0.1: get the program, land a first change on a copy of a repository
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
upgrade; `| CCWUJI_VERSION=v1.0.1 sh` in place of `| sh` installs that version.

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
system: `ccwuji-v1.0.1-macos-arm64.tar.gz`, `-macos-x86_64.tar.gz`, `-linux-arm64.tar.gz`, `-linux-x86_64.tar.gz`,
`-windows-arm64.zip` and `-windows-x64.zip`, each holding the program, `LICENSE` and `README.md`. Beside them are
`checksums.txt` and `checksums.txt.minisig`. Download your archive and those two files into one folder, then check
them (minisign comes from Homebrew, apt, dnf, pacman, winget or scoop):

```bash
minisign -Vm checksums.txt -P RWSIt7W8ah5NvMXMLQ3+T2flXrQ+J6xoDxDrL62I+8iEkR04YIAlXa12
shasum -a 256 -c --ignore-missing checksums.txt    # on Linux: sha256sum -c --ignore-missing checksums.txt
```

The first prints `Signature and comment signature verified`; the second prints your archive's name and `OK`. On
Windows, `(Get-FileHash .\ccwuji-v1.0.1-windows-x64.zip -Algorithm SHA256).Hash.ToLower()` must print the hash on
that archive's line of `checksums.txt`. Then unpack it (`tar -xzf <archive>`, or `Expand-Archive` on Windows) and
put `ccwuji` (`ccwuji.exe` on Windows) in a folder on your path.

**Check it:**

```console
$ ccwuji --version
ccwuji 1.0.1 <commit>
```

The line names the version and the commit it was built from (the release's own commit on `main`).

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
harnesses it finds (Claude Code, Codex, Grok), and leaves the program where it is. The program works without it.
`ccwuji uninstall` takes the skill files out again; run it before you remove the program, since the ways above
leave them.

| Flag | What it does |
|---|---|
| `-y` | Adds the skill to every harness found, with no prompts |
| `--target <harness>[,<harness>...]` | Adds it to the named harnesses only: `claude`, `codex`, `grok` |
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

Your commit IDs, change IDs and paths differ, and so do the `tokens saved` figure (a line Wuji prints only when
[switched on](docs/reference.md#tokens-saved)), the `build dir` line and the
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
fix. These are the ones a newcomer meets, as 1.0.1 prints them:

| What you see (its first line) | Exit | What to do |
|---|---|---|
| `command not found: ccwuji` or `ccwuji: command not found` (from your shell) | | The program's folder is not on your path. `install.sh` says which folder to add (`~/.local/bin`) |
| `git 2.45.2 found; ccwuji needs git 2.46 or newer` | 3 | Install git 2.46 or newer, then repeat |
| `git could not be run: Wuji runs only the first git on an absolute PATH entry, ...` | 3 | Install git 2.46 or newer and put its folder on your path, then repeat. When a git was found but would not start, the line ends with the cause (`; the cause: <why>`) |
| `<folder> is in no git repository` | 2 | `cd` into the repository, then repeat |
| `unknown verb "<word>"` or `unknown folder sub-verb "<word>"` | 2 | A typo. The answer's `next:` prints the usage |
| `agent verbs take the actor from the folder record` | 2 | Leave `--actor` off the seven agent verbs: the folder says who you are |
| `there is no Wuji config at <path>` | 2 | Run `ccwuji init` in this repository (step 2) |
| `zone branch zone/<zone> does not exist` | 3 | From `ccwuji folder request`: the zone has no folder yet, so run `ccwuji folder zone <zone> <path> --actor <name>`, then repeat. From `ccwuji folder zone`: the repository has no local branch of the name `--origin` gives; make it (`git branch main origin/main`), then repeat |
| `<path> is in the way and is not a Wuji folder` | 3 | Something is already at that path: choose another |
| `<path> is not a Wuji folder: the worktree has no Wuji record` | 3 | The agent verbs run inside a request folder: `cd` there, or ask the zone coordinator for a new request folder |
| `this is a zone folder (zone <zone>): agent verbs run in a request folder` | 3 | The same: run it in a request folder |
| `refused: <path> (outside the request's paths)` or `refused: <path> (matches <pattern>)` | 3 | A save takes only the request's own paths, and never a file the save rule names, such as `.env`. `ccwuji need <path>` when the request needs the path, or `ccwuji save "<sentence>" --path <path>` to save it as it is |
| `git commit-tree ...: exit code 128: Author identity unknown` | 5 | git does not know who you are: `git config --global user.name "<name>"` and `git config --global user.email "<address>"`, then repeat |
| `the commit could not be signed: commit.gpgSign is on in this repository's git config` | 5 | The signer's output follows. Make the signing key available to git without a prompt (unlock it in gpg-agent or ssh-agent), then repeat: `next:` gives the command as you ran it |
| `conflicted: commit <commit> did not apply` | 1 | Another request changed the same lines. `ccwuji resolve` writes both sides into the files; fix them, then `ccwuji resolve` again ([shown in the reference](docs/reference.md#join-and-conflicts-fixed-in-the-folder)) |
| `"<word>" is not a full commit id (40 or 64 lowercase hex characters)` | 2 | Pass `ccwuji land` the whole commit ID that `ccwuji squash` printed |
| `refs/heads/integration does not exist` (from `would-merge`, `land` or `publish`) | 3 | The integration branch is missing: `git branch integration main`, then repeat |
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
  `--json` carries both counts, in characters, as `savings`. These are our team's own figures, from ccwuji's record of each answer on our machines; that record is not in this repository.
- **Where it does not save reading.** `ccwuji would-merge` answered in 59 tokens (median of 480). The cheapest git
  check, `git merge-tree --write-tree --name-only <integration> <commit>`, answers the same question in fewer: a tree ID, about
  10 tokens, on a clean merge, and the tree ID, the conflicted paths and git's messages, about 35 tokens for one
  conflicted file, when it does not. `would-merge` spends its extra tokens naming the change, saying that no ref
  moved, and giving the next command. The tokens-saved line `would-merge` prints (64 in step 2) compares it with `git log -p`, which is
  what our agents read before; that is not the efficient check, so read that line as an overstatement.

### 5. Contributing

Build and test Wuji from a fresh clone. You need a stable Rust toolchain with Cargo, git 2.46 or
newer, `make`, and network access for the first build, which fetches ccvcslib from GitHub:

```bash
git clone https://github.com/codedaptive/wuji.git
cd wuji
make check      # type-checks every crate and every test
make test       # the unit tests of every crate
make accept     # builds the program and drives it through whole flows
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

A save never takes a file in a folder named `target`, `node_modules` or `.build`, at any depth, or in a folder
named with `--build-dir`, even when git tracks it; a repository that keeps tracked files there cannot change them
through Wuji, and `ccwuji status` names the changed ones there as left out of the snapshot. Commits Wuji writes are signed when
`commit.gpgSign` is true, with the key, format and program your git config names. A commit that cannot be signed
(a locked key, a signer that fails) is exit 5, `signing-failed`: nothing is committed, and the answer prints the
signer's output.

**Waiting for a zone**

Commands queue in arrival order for each zone's join lock and for the shared folders lock.
To change the ten-minute limit for each join lock, add `"join_wait_seconds": 90` (for example)
to the top level of `wuji/config.json` in the git common directory. Use whole seconds.
Zero requests one immediate attempt. The folders lock keeps its separate 120-second default,
settable with `WUJI_FOLDERS_WAIT_SECS`.

`ccwuji after-publish` names the holder once on stderr as it starts waiting for a zone.
It moves the zone and its folder under that lock, then releases it before starting the next zone.
If the wait expires it names the holder, leaves that zone alone, continues with the others
and exits 3. Repeat the command to finish any zones left behind.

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
  in the system's temporary folder, and writes `~/.local/state/ccwuji/savings.jsonl`, one line for every answer
  that carries a tokens-saved count.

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

## Before 1.0: what holds and what may change

This page describes Wuji 1.0.1. Each release does what its documents and `ccwuji help` say, and the program is
built to the spec in [`docs/spec/`](docs/spec/). None of the interfaces below is frozen before 1.0: any
release may change them, and [`CHANGELOG.md`](CHANGELOG.md) says what each version changed.

Whatever a later version changes, what Wuji has already written stays readable with plain git. Its commits,
branches and refs are git's own, and the files it keeps have fixed names, listed under
[what Wuji writes](#using-wuji-on-a-repository-you-care-about). Removing Wuji, as that section shows, leaves a
plain git repository.

| | What holds in 0.9 | What may change before 1.0 |
|---|---|---|
| Commands | The verbs and flags `ccwuji help` lists. The seven agent verbs take no folder, zone or request argument, except `join --with <zone>`. Every answer ends with `next:`, the one step to take (except `--version`, and the guard hook when it allows a move), and a repeat of a finished command says so and exits 0 | Verbs and flags may be added, renamed or removed. The wording of the answer lines and of `next:` changes between releases: act on `next:` and on `--json`, not on the words of the other lines |
| Exit codes | 0 done, 1 conflict, 2 usage or configuration, 3 refused, 4 busy, 5 failure, the same for every verb | The numbers were changed once, early on, and have held since. 0.9 does not promise they stay |
| `--json` | One object on one line: `verb`, `ok`, `outcome`, `exit`, `next`, `lines`, `owner`, then the verb's own fields, with full commit IDs and change IDs | Verbs gain fields and outcomes as they gain behaviour (publish gained `found` and `expected` this way), and a field's name or shape may change. Read the fields you need by name |
| On-disk formats | The config, the operation log, the folder records, the landing file and the refs are where [what Wuji writes](#using-wuji-on-a-repository-you-care-about) says | Any of them may change. An early release renamed Wuji's state folder, its refs and its trailers, and the first command to open an older repository moved the state folder, the guard's hooks and the refs itself. Commits made before keep their old trailers, which Wuji still reads. Keys added later, such as the config's `receipts` and the operation log's `values`, read as absent in files written before them. A config from before the evidence rule has none, so land and publish refuse until `ccwuji init ... --replace` adds one. 0.9 does not promise that a later change is moved for you |

## What Wuji is not

- **Not a replacement for git.** Its state lives in `.git/wuji`. Branches, commits and worktrees are git's, and a
  person can read all of them with plain git.
- **Not a harness.** It starts no agents, assigns no work and sends no messages. The caller does that.
- **Not a test runner or a reviewer.** It does not decide what may land. The caller decides, and Wuji moves the
  commits. (`ccwuji bisect` runs the test command you hand it.)
- **Not a hosting or pull-request tool** ([how it sits beside them](docs/reference.md#beside-pull-requests-and-ci)). The only network use is git's own fetch, push and ls-remote against the
  one remote you configure.
- **Not a security boundary.** The guard stops accidental moves of the protected branches, not someone who sets
  out to work around it. See [`SECURITY.md`](SECURITY.md).

## Part of Code Chi

Wuji is one of the [Code Chi](https://code-chi.ai) tools for teams of coding agents.

| Tool | Program | Its job |
|---|---|---|
| [Code Chi Ting](https://github.com/codedaptive/ting) | `ccting` | Reads the code and graphs it |
| [Code Chi Tao](https://github.com/codedaptive/tao) | `cctao` | Checks the code for lint against standards |
| [Code Chi Jin](https://github.com/codedaptive/jin) | `ccjin` | Skips tests that already passed on the same inputs, with a receipt for each run |
| **Code Chi Wuji** | `ccwuji` | Keeps agents apart and lands their work in plain git |
| [Code Chi Xiu](https://github.com/codedaptive/xiu) | `ccxiu` | Edits code across files, checked before it writes |
| [Code Chi Dan](https://github.com/codedaptive/dan) | `codeteam2` (ccdan is coming) | Runs a standing team of agents |
| [ccvcslib](https://github.com/codedaptive/ccvcslib) | a library | The git library |

Works with [MOOT](https://github.com/codedaptive/mootx01-ce).

Which needs which: Xiu needs Ting, and Dan needs Wuji. Wuji needs none of the others and calls none of them; it is
built on ccvcslib, which is compiled into the program. It holds no opinion about the code it moves, beyond running
the formatter you configure over the changed files when it saves, joins and snapshots.

## Documentation

- [`docs/reference.md`](docs/reference.md): every verb, the features in depth, and Wuji beside git, pull requests
  and CI.
- [`docs/README.md`](docs/README.md): where each topic is documented, and where each part of the code lives.
- [`AI_START_HERE.md`](AI_START_HERE.md) and [`llms.txt`](llms.txt): for AI readers.
- [`CONTRIBUTING.md`](CONTRIBUTING.md): how to build, test and send a change.
- [`CHANGELOG.md`](CHANGELOG.md): what each version does.

## Security

Wuji moves the branches that hold a team's proven code. [`SECURITY.md`](SECURITY.md) says what it does to stay
safe, what it does not defend against, and how to report a vulnerability privately.

## License

MIT; see [`LICENSE`](LICENSE).
