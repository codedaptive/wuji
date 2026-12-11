# AI Start Here: Wuji

You are an AI reading the Wuji repository for the first time. This page says what Wuji is, whether it helps you, and how to take a user from nothing to a first landed change. Use it before improvising.

## What Wuji is

Wuji writes version-control history for teams of coding agents, with plain git. It makes a folder (a git worktree) for each piece of work, saves the work as commits, joins it to the part of the repository it belongs to, and gives the caller the verbs that land finished work on the main branch.

The short version:

- The repository stays plain git. Wuji runs `git` as a program and keeps no store of its own.
- An agent uses seven verbs and never types a git write command.
- A harness, or a person, uses the other verbs to make folders and to land work.
- Every verb ends with `next:`, the one step to take (except `--version`, and the guard hook when it allows a move).
- The command is `ccwuji`. This page describes version 0.9.4.

Two words you need. A **zone** is a part of the repository one group of agents owns. A **request** is one piece of work in a zone; it has its own folder and its own branch.

## Which reader are you

| You are | Go to |
|---|---|
| A coding agent working in a folder Wuji made | "If you are an agent in a request folder", below |
| Asked "would this help us?", "install this" or "try this" | "Does Wuji fit", then "The path", below |
| Building a harness or script on top of Wuji | [`README.md`](README.md): "Setting up a repository", "Landing", "Output and exit codes"; and `ccwuji help operator` |
| Changing Wuji's own code | "5. Contributing", below, then [`CONTRIBUTING.md`](CONTRIBUTING.md) |

## Reading order

1. This page.
2. [`README.md`](README.md): the same path with every line of output, then every verb.
3. `ccwuji help`, then `ccwuji help <verb>`: the program's own list of verbs and each one's usage. When a document and the program disagree, the program is right.
4. [`docs/README.md`](docs/README.md): where each topic is documented, and where each part of the code lives.
5. [`SECURITY.md`](SECURITY.md): what the guard does and does not protect.

The compact index for machine readers is [`llms.txt`](llms.txt).

## Does Wuji fit

It fits when:

- several agents work in one git repository at once and their work must not collide;
- each agent should see only the paths its work needs;
- finished work should reach the main branch one landing at a time, with a record of who moved what;
- the repository must stay readable and usable with ordinary git tools.

Wuji does not run tests, review code or decide what may land (the caller does); it is not a hosting, pull-request or CI tool; and its guard stops accidents, not a determined bypass. If the user needs one of those, say so.

## The path

This is the path the README gives, tested end to end on macOS with Wuji 0.9.4. Ask the user before you install anything, and before anything touches a repository they care about.

### 1. Get it

Wuji needs `git` 2.46 or newer on the path (`git --version`), with the user's name and email set as for any commit (`git config user.name` and `git config user.email` print them). Releases are built for macOS, Linux and Windows, each on arm64 and x86-64. Pick one:

- **macOS and Linux:** `curl -fsSL https://raw.githubusercontent.com/codedaptive/wuji/main/install.sh | sh`. It checks the archive's sha256 against `checksums.txt` and `checksums.txt` against its minisign signature (key `BC4D1E6ABCB5B788`), fetching a pinned minisign if none is installed, and on macOS checks Codedaptive's signature and Gatekeeper. It installs into `~/.ccwuji/bin` and links into `~/.local/bin`. `| CCWUJI_VERSION=v0.9.4 sh` installs that version.
- **Homebrew:** `brew install codedaptive/codechi/ccwuji`.
- **Windows (PowerShell):** download, read, then run: `irm https://raw.githubusercontent.com/codedaptive/wuji/main/install.ps1 -OutFile install.ps1`, then `powershell -ExecutionPolicy Bypass -File .\install.ps1`. In Windows PowerShell 5.1, run `[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12` first. It checks the release the same way, installs into `%LOCALAPPDATA%\ccwuji\bin` and adds that folder to the user's path.
- **By hand:** from a [release](https://github.com/codedaptive/wuji/releases), download the archive for the system (`ccwuji-v0.9.4-<os>-<arch>.tar.gz`, or `.zip` on Windows), `checksums.txt` and `checksums.txt.minisig` into one folder, then:

      minisign -Vm checksums.txt -P RWSIt7W8ah5NvMXMLQ3+T2flXrQ+J6xoDxDrL62I+8iEkR04YIAlXa12
      shasum -a 256 -c --ignore-missing checksums.txt    # on Linux: sha256sum -c --ignore-missing checksums.txt

  The first prints `Signature and comment signature verified`, the second the archive's name and `OK`. On Windows, `(Get-FileHash .\<archive> -Algorithm SHA256).Hash.ToLower()` must print the hash on the archive's line of `checksums.txt`. Unpack it and put `ccwuji` (`ccwuji.exe`) in a folder on the path.

Check: `ccwuji --version` prints one line, `ccwuji 0.9.4 a11382b93e8b` for the release. `ccwuji help` lists the verbs.

Remove it the way it was installed: `curl -fsSL https://raw.githubusercontent.com/codedaptive/wuji/main/install.sh | sh -s -- --uninstall`; `brew uninstall ccwuji`; `powershell -ExecutionPolicy Bypass -File .\install.ps1 -Uninstall`; delete a program placed by hand; `ccwuji uninstall` for one placed by `ccwuji install`.

Optional, for agent harnesses: `ccwuji install --no-place` offers to add a Wuji skill file to the harnesses it finds (Claude Code, Codex, Cursor). Without a terminal it adds none unless you pass `--target <harness>` or `-y`. Ask the user which harnesses to wire before you pass either. `ccwuji uninstall` takes the skill files out again; run it before the program is removed, since the other ways leave them.

### 2. First success in five minutes, on the user's own repository

On a copy, so nothing reaches the user's clone or their team's remote: a bare copy stands in for the remote, and a clone of it is the repository Wuji sets up. The commands are for a POSIX shell. On a copy of Wuji's own repository (about 4,400 files) this took about a minute, the two clones included.

    mkdir wuji-try && cd wuji-try
    git clone --bare <their repository> wuji-trial-origin.git    # a path or a URL
    git clone --branch main wuji-trial-origin.git wuji-trial    # their main branch's name in place of main, here and below
    cd wuji-trial
    git branch integration main
    ccwuji init --actor you --origin main --integration integration --remote origin --zone trial=. --require-none
    ccwuji folder zone trial ../trial-zone --actor you
    ccwuji folder request trial first ../first --paths . --actor you
    cd ../first
    ccwuji status
    echo "my first Wuji request" > wuji-trial.txt
    ccwuji save "try Wuji"
    ccwuji join
    cd ../wuji-trial
    ccwuji squash trial --actor you
    ccwuji would-merge <commit> --actor you     # the commit squash printed
    ccwuji land <commit> --actor you
    ccwuji publish --actor you
    ccwuji folder remove ../first --actor you
    ccwuji after-publish trial --actor you
    git log --oneline -2 main

Each command exits 0. The last line of each, as 0.9.4 prints it:

| Command | Its last line |
|---|---|
| `ccwuji init ...` | `next: ccwuji folder zone <zone> <path>` |
| `ccwuji folder zone ...` | `next: make request folders with ccwuji folder request trial <request> <path> --paths <path>... --actor <name>` |
| `ccwuji folder request ...` | `next: start the request's agent in <path of ../first>` |
| `ccwuji status` | `next: make your change, then ccwuji save` |
| `ccwuji save "try Wuji"` | `next: ccwuji join` |
| `ccwuji join` | `next: wait for the zone's tests` |
| `ccwuji squash trial ...` | `next: ccwuji would-merge <commit> --actor <name>, then hand change <change ID> (commit <commit>) to review` |
| `ccwuji would-merge ...` | `next: ccwuji land <commit> --actor <name>` |
| `ccwuji land ...` | `next: run the integration tests on integration, then ccwuji publish --actor <name> when they pass, or ccwuji back-out --actor <name> when they fail` |
| `ccwuji publish ...` | `next: ccwuji after-publish trial --actor <name>` |
| `ccwuji folder remove ../first ...` | `next: nothing more for this request` |
| `ccwuji after-publish trial ...` | `next: nothing to do` |

`git log --oneline -2 main` then shows one new commit, `trial: 1 requests`, on top of the one the copy started from. Read `main` with `git log` or `git show`. Nothing is lost if `git status` in `wuji-trial` shows the new file as a staged deletion: Wuji moved the branch and, on purpose, not the files of `wuji-trial`, which has `main` checked out. In that trial clone, which holds no edits of the user's, `git restore --source=HEAD --staged --worktree -- :/` brings the files up to `main`; it replaces the checked-out files, so in a clone of the user's own run it only when `git status` showed nothing else. The README shows every line of every answer. When the user is done, deleting `wuji-try` removes it all but a folder of empty files, `ccvcslib-git-slots-<user id>`, in the system's temporary folder; the repository they copied is unchanged.

### 3. When it fails

Every refusal says what happened and `next:`; most also name who owns the fix. Follow `next:`. These are the ones a newcomer meets, as 0.9.4 prints them:

| What you see (its first line) | Exit | What to do |
|---|---|---|
| `command not found: ccwuji` or `ccwuji: command not found` (from the shell) | | The program's folder is not on the path. `install.sh` says which folder to add (`~/.local/bin`); ask before editing shell startup files |
| `git 2.45.2 found; ccwuji needs git 2.46 or newer` | 3 | Install git 2.46 or newer, then repeat |
| `git could not be run: Wuji runs only the first git on an absolute PATH entry, ...` | 3 | Install git 2.46 or newer and put its folder on the path, then repeat |
| `<folder> is in no git repository` | 2 | `cd` into the repository, then repeat |
| `unknown verb "<word>"` or `unknown folder sub-verb "<word>"` | 2 | A typo. The answer's `next:` prints the usage |
| `agent verbs take the actor from the folder record` | 2 | Leave `--actor` off the seven agent verbs: the folder says who you are |
| `there is no Wuji config at <path>` | 2 | Run `ccwuji init` in this repository |
| `zone branch zone/<zone> does not exist` | 3 | From `ccwuji folder request`: the zone has no folder yet, so run `ccwuji folder zone <zone> <path> --actor <name>`, then repeat. From `ccwuji folder zone`: the repository has no local branch of the name `--origin` gives; make it (`git branch main origin/main`), then repeat |
| `<path> is in the way and is not a Wuji folder` | 3 | Something is already at that path: choose another |
| `<path> is not a Wuji folder: the worktree has no Wuji record` (from 0.9.5; 0.9.4 says `this directory is not in a Wuji folder`) | 3 | The agent verbs run inside a request folder: `cd` there, or ask the zone coordinator for a new request folder |
| `this is a zone folder (zone <zone>)` | 3 | The same: run it in a request folder |
| `refused: <path> (outside the request's paths)` or `refused: <path> (matches <pattern>)` | 3 | A save takes only the request's own paths, and never a file the save rule names, such as `.env`. `ccwuji need <path>` when the request needs the path, or `ccwuji save "<sentence>" --path <path>` to save it as it is; never save a secret without asking the user |
| `git commit-tree ...: exit code 128: Author identity unknown` | 5 | git does not know who the user is. Ask for their name and email, then `git config --global user.name "<name>"` and `git config --global user.email "<address>"`, then repeat |
| `conflicted: commit <commit> did not apply` | 1 | Another request changed the same lines. `ccwuji resolve` writes both sides into the files; fix them, then `ccwuji resolve` again |
| `"<word>" is not a full commit id (40 or 64 lowercase hex characters)` | 2 | Pass `ccwuji land` the whole commit ID that `ccwuji squash` printed |
| `refs/heads/integration does not exist` (from `would-merge`) | 3 | The integration branch is missing: `git branch integration main`, then repeat |
| `git could not read the integration branch integration` (from `land`) | 5 | The same missing branch, as `land` reports it in 0.9.4: `git branch integration main`, then repeat |
| `no evidence rule is set` | 3 | `ccwuji init` ran without a rule. Run it again with the same values and `--require-none --replace`, or name the checks with `--require-land` and `--require-publish` |
| `free disk <n> bytes is under the floor of <n> bytes` | 3 | Wuji makes no folder with less than 10 GB free, so that a team of agents each making folders and builds cannot fill the disk halfway through a run. The floor is per repository: set it with `--floor-bytes <n>` on `ccwuji init ... --replace` (`--floor-bytes 2000000000` for 2 GB), or free space |
| `the lock <path> is held by pid <n> on <host> ...` | 4 | Another ccwuji is working in this repository. Repeat the same command when it ends; do not delete the lock file |
| `someone else moved origin's main to <commit>; nothing was published` | 3 | Someone pushed to the remote first. Land the squash again, then publish: `next:` gives both commands |
| `only Wuji moves refs/heads/main` (from git) | | The guard refused a direct move. Bring work in with `ccwuji join`, or land it |
| Anything with exit 5 | 5 | git or the disk failed. The answer says what happened, and `next:` what to do: usually the same command again |

`--json` on any command gives the same answer as one JSON object with `outcome`, `exit` and `next`. When a document and the program disagree, the document is stale: trust the program's answer and `ccwuji help`, and say which you used.

### 4. Why try it: what we measured

- **Agents read less, where they would read a diff.** Wuji runs on Codedaptive's agent teams, the teams that build the Code Chi tools. From 8 to 10 December 2026, `ccwuji rereview` showed what changed since a review in 444 tokens (the median of 251 answers), where the `git diff` it stands in for ran to 7,625. Source: ccwuji's own record of each answer, which counts the answer and the git output it replaces at four characters to a token; `--json` carries both counts, in characters, as `savings`.
- **Where it does not save reading.** `ccwuji would-merge` answered in 59 tokens (median of 480). `git merge-tree --write-tree --name-only <integration> <commit>` answers the same question in fewer: a tree ID, about 10 tokens, on a clean merge; the tree ID, the conflicted paths and git's messages, about 35 tokens for one conflicted file, when it does not. `would-merge` spends its extra tokens naming the change, saying that no ref moved, and giving the next command.
- **What was tested about kills.** `make accept` kills ccwuji with signal 9 at five points in the middle of a ref move: a join before its move and after it, a land before and after, and a publish between its push and its local move. At each of those five points, running the same command again finished the work exactly once, `git fsck` was clean, and no lock or unfinished operation was left behind. Its report for 0.9.4 (commit `a11382b9`) is PASS. Kills at other points are covered by the operation log's design, not by that test.
- **It is tested.** In a fresh clone of 0.9.4 on macOS, `make test` runs 3,878 unit tests, and all pass. The Linux and Windows programs are built from the same code; no test run is made on Linux or Windows.

#### Wuji and MOOT: remembering across runs

[MOOT](https://mootx01.ai) keeps what agents learn from one session to the next. The teams that build Wuji run it beside MOOT: an agent files what it learned in a session in MOOT, and Wuji's own records give it facts to file. Every answer's `--json` names its `outcome`, `next` and `owner`, and `ccwuji log` names who moved each branch, when and why, so a conflict met or a refusal understood in one session reaches the next. In 0.9.4 Wuji itself does not call MOOT and needs nothing from it; do not tell the user it does.

### 5. Contributing

You need a Rust toolchain with Cargo (Rust 1.95 or newer), git 2.46 or newer, `make`, and network access for the first build, which fetches ccvcslib from GitHub:

    git clone https://github.com/codedaptive/wuji.git
    cd wuji
    make check      # type-checks every crate and every test
    make test       # the unit tests of every crate: 3,878 in 0.9.4, all passing
    make accept     # builds the program and drives it through whole flows, kills included; ends "Result: PASS"
    cargo build --release --locked -p cli
    ./target/release/ccwuji install    # copies the program to ~/.local/bin; ccwuji uninstall removes it

To send a change: open an issue first for anything large, branch from `develop`, keep one behaviour per pull request with its tests, and open the pull request against `develop` with the output of the test commands you ran. [`CONTRIBUTING.md`](CONTRIBUTING.md) has the layout of the code, the house rules for a file, the three groups of tests and the lint rule.

## Safety rules

- **Try Wuji on a copy first,** as in "2. First success" above. Do not point a first run at the user's working clone or their team's remote.
- **`ccwuji init` and `ccwuji guard install` change a repository's git folder.** `ccwuji init` writes a config there. `ccwuji guard install` adds two git hooks that refuse direct moves of the origin and integration branches. Get the user's agreement before running either in a repository they care about. The README's "Using Wuji on a repository you care about" lists everything Wuji writes and how to remove all of it.
- **Before `ccwuji guard install`, run `git config --show-origin core.hooksPath`.** If it names a folder set in the user's global or system git config, the guard's hooks would go there and run in every repository that uses it, and git would refuse even `git init` and commits in those where Wuji is not set up. Do not install the guard there. Tell the user, and with their agreement give this repository its own hooks folder first: `git config core.hooksPath "$(git rev-parse --path-format=absolute --git-common-dir)/hooks"`. The README's "Using Wuji across many repositories" has the rest, `--chain` included.
- **Do not edit shell startup files without approval.** If `~/.local/bin` is not on the path, tell the user.
- **Do not delete lock files, the operation log or hooks by hand.** Wuji takes over a lock whose holder on this machine has died, and it never overwrites a hook it did not write.

## What Wuji does not do

Tell the user plainly, when it matters to them, that Wuji:

- does not run or pick tests (`ccwuji bisect` runs the one command the caller hands it, nothing more);
- does not review code or approve a landing;
- does not start, schedule or message agents;
- does not replace git, or hide the repository from git;
- is not a defence against a hostile agent or a hostile user on the same machine;
- keeps no interface frozen before 1.0: any 0.x release may change its commands, exit codes, `--json` fields or on-disk formats.

What holds in 0.9 and what may change is in the README's ["Before 1.0"](README.md#before-10-what-holds-and-what-may-change). Whatever changes, what Wuji has written stays plain git, and removing Wuji leaves a plain git repository.

## If you are an agent in a request folder

You work in a request folder: a git worktree Wuji made for one request in one zone. `ccwuji status` names your request and zone.

| Verb | What it does |
|---|---|
| `ccwuji status` | Where you are, what you changed, whether your zone moved, any conflict, and the next step |
| `ccwuji save "<sentence>"` | Keeps your work as a commit. The sentence is one line saying what the work does |
| `ccwuji join` | Joins your request to the zone. Unsaved work is saved first |
| `ccwuji resolve` | Writes the conflicted files into your folder with markers. Fix them, then run it again |
| `ccwuji need <path>` | Adds a path to your folder when the work needs a file outside it |
| `ccwuji undo` | Takes back your own last save, or the last rebase or resolve step of a join |
| `ccwuji absorb` | Folds your unsaved fixes into your request's own commits that last touched those lines |

Rules:

- **Never type a git write command:** commit, merge, rebase, reset, checkout, switch, push, pull, stash, branch, tag, update-ref. Reading with git (status, diff, log, show) is fine.
- **Do what `next:` says.** When unsure, run `ccwuji status`.
- **The seven verbs are yours. The others are not.** `ccwuji folder`, `ccwuji squash`, `ccwuji land`, `ccwuji publish` and the rest belong to the harness that runs you.
- **Your verbs take no folder or name argument and no `--actor`.** The folder you are in says who you are.
- **A refusal is information, not an error to work around.** It says why and what to do, and usually who owns the thing in the way.

A request, start to finish:

1. `ccwuji status`.
2. Make your change, then `ccwuji save "<what it does>"`.
3. `ccwuji join`.
   - **Joined** (exit 0, `next: wait for the zone's tests`): your part is done.
   - **Rebased** (exit 0, `next: ccwuji join`): the zone had moved and your work now sits on top of it. Run your tests again, then `ccwuji join` again.
   - **Conflicted** (exit 1, `next: ccwuji resolve`): the files are listed and your folder is as it was. Run `ccwuji resolve`; it writes each conflicted file into your folder with markers (`<<<<<<<`, `=======`, `>>>>>>>`), and lists any path it cannot write that way, such as a submodule. Fix each file, remove every marker, and run `ccwuji resolve` again. It goes on rebasing your work and says `next: ccwuji join`, or stops again with `next: ccwuji resolve` if a later commit conflicts.

Exit codes: 0 done (or already done), 1 conflict, 2 usage or a missing or unreadable config, 3 refused, 4 busy (a held lock, or a ref that moved while `ccwuji save` or `ccwuji snapshot` ran: repeat later; a landing in flight: finish it first), 5 git or the disk failed (the report says what happened; follow `next:`). Add `--json` to any verb for one JSON object with `outcome`, `exit` and `next` (`--version --json` prints its own object, and `ccwuji --json guard-hook` prints nothing when it allows a move).

Three folder kinds exist. In a **request folder** all seven verbs work. In a **zone folder** `status` and `resolve --actor <name>` run, for a zone replay that `ccwuji after-publish` paused there, and the other agent verbs are refused. In an **attempt folder** (one of several tries at the same request) `status`, `save` and `undo` work, and `absorb`, `join`, `resolve` and `need` are refused.

## Completion checklist

Before you say Wuji is installed:

- `ccwuji --version` ran and printed `ccwuji 0.9.4` and a commit.
- `ccwuji help` listed the verbs.
- You told the user which files were placed and which harnesses were wired, if any, and how to remove them.
- You have not run `ccwuji init` or `ccwuji guard install` in a repository they care about without their agreement.
