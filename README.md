<img src="docs/assets/wuji-hero.png" alt="Code Chi Wuji. A worktree for each agent." width="100%">

# Code Chi Wuji

Wuji gives each coding agent a Git worktree and a branch for one task. Two agents can edit the same file
without writing over each other's working copies. When their edits conflict, the second agent can resolve
that conflict in its own folder before the shared branch moves.

The command is `ccwuji`. A **request** is one task. A **zone** is where related requests come together.
You can review the zone's work as one change, try it on an integration branch and decide whether to publish.
The commits are ordinary Git commits. You can inspect them with the tools you already use.

[Install](#install) · [Try a request](#try-a-request) · [Work with a team](#work-with-a-team) ·
[Safety](#what-is-shared) · [Remove Wuji](#remove-wuji) · [Command reference](docs/reference.md)

<a id="1-get-it"></a>

## Install

Put Git 2.46 or newer on your `PATH`. Pick **one** installation method.

**Homebrew on macOS or Linux**

```sh
brew install codedaptive/codechi/ccwuji
```

**Shell installer on macOS or Linux**

On an Intel Mac, install [minisign](https://jedisct1.github.io/minisign/) first. In a new, empty directory,
download and inspect [the installer](install.sh) before running it:

```sh
curl -fsSLo install.sh https://raw.githubusercontent.com/codedaptive/wuji/main/install.sh
```

```sh
sh install.sh
export PATH="$HOME/.local/bin:$PATH"
```

The installer puts the program in `~/.ccwuji/bin` and links it into `~/.local/bin`. If needed, add the latter
to your shell's startup configuration.

**Windows PowerShell**

Download [the PowerShell installer](install.ps1) into an empty directory. Inspect it before running it.

```powershell
[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
irm https://raw.githubusercontent.com/codedaptive/wuji/main/install.ps1 -OutFile install.ps1
```

```powershell
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

Open a new terminal so the change to your user `PATH` takes effect.

Both scripts check the signed checksum list and the archive checksum. For manual downloads, see the
[release assets](https://github.com/codedaptive/wuji/releases/latest) and [verification instructions](SECURITY.md).

<a id="first-run-in-two-minutes"></a>

## Try a request

Start in a POSIX shell with Git and Wuji installed. This example creates a repository and a local bare remote
in a new temporary directory. It needs no hosting account, existing project or agent. Run the blocks in order
in the same shell. Stop if a command fails.

```sh
git --version
ccwuji --version
trial=$(mktemp -d) && cd "$trial" && pwd
```

Confirm that `pwd` printed a new temporary directory before creating anything. Save that path for cleanup.

```sh
git init --bare origin.git
git init -b main repo
cd repo
git config --local user.name 'Wuji Trial'
git config --local user.email 'trial@example.invalid'
mkdir src
printf 'hello\n' > src/greeting.txt
git add src/greeting.txt
git commit -m 'Start the example'
git remote add origin ../origin.git
git push origin main
git branch integration main
git switch --detach main
```

The push seeds the new local remote. Detaching leaves `main` free to move without leaving a checked-out copy
behind. If Git requires signed commits, the signing key must be available to Git for both `git commit` and
`ccwuji save`.

**Set up one zone and one request.** Run these commands from `repo`. The zone covers the tree; the request
starts with `src`. `--require-none` is for this disposable example, not a recommendation for team policy.

```sh
ccwuji init --actor demo --origin main --integration integration --remote origin --zone app=. --require-none
ccwuji folder zone app ../app-zone --actor demo
ccwuji folder request app greeting ../greeting --paths src --actor demo
```

Folder creation uses a 10 GB free-space floor by default. To set a different floor for this trial, repeat the
full `ccwuji init` command above with `--floor-bytes <n> --replace` (use a byte count for `<n>`), then retry
the folder command that was refused.

**Work in the request folder.** Wuji identifies the request from this folder. `save` makes a commit on the
request branch; `join` brings the work into the zone. Neither command publishes it.

```sh
cd ../greeting
ccwuji status
printf 'hello from Wuji\n' > src/greeting.txt
ccwuji save "Change the greeting"
ccwuji join
cd ../repo
git diff main zone/app -- src/greeting.txt
```

Look for `-hello` and `+hello from Wuji`. The zone now has the edit and `main` still has the original.
You can stop here. After leaving the directory and closing any processes using it, remove **only the temporary
directory you created**, identified by the path you saved. It contains the repository, both worktrees and the
local remote. Leave the shared lock files described [below](#what-is-shared) alone.

### Try a conflict between two agents

For a longer example, download [the two-agent script](docs/examples/two-agents.sh) into a fresh, empty
folder. It needs a Git author name and email available to new repositories. The identity you set inside
`repo` above applies only there. Check `git config user.name` and `git config user.email` from the new folder.

```sh
curl -fsSLo two-agents.sh https://raw.githubusercontent.com/codedaptive/wuji/main/docs/examples/two-agents.sh
```

Read the script, then run `sh two-agents.sh`. It creates its own temporary repository and local remote.
Both agents edit the same line. Watch for the conflict in `src/app.txt`, its resolution in the second request,
and the final Git log. The script publishes to the local trial remote. For cleanup, use the directory printed
after `working in` for this run, not the shared lock directory.

## Work with a team

A person or an agent harness handles setup and publication. Give each agent its request folder as its working
directory. A typical handoff looks like this:

| Where | Action |
|---|---|
| Request | Check `ccwuji status`. Use `ccwuji need <path>` if a required path is missing. Review the changes before saving. |
| Request | Run `ccwuji save "Describe the change"`, then `ccwuji join`. A join can also save outstanding edits. |
| Request, on conflict | Run `ccwuji resolve` to write conflict markers, edit the named files, then run `ccwuji resolve` again and follow `next:`. |
| Zone | Run the zone's checks. Use `ccwuji squash <zone> --actor <name>` to prepare one change for review. |
| Repository | Pass the **commit** printed by squash to `ccwuji would-merge <commit> --actor <name>`. This checks mergeability, not correctness. |
| Integration | After review, `ccwuji land <commit> --actor <name>` puts the change on integration. Test that revision, not the original request. |
| Repository | If the checks pass, `ccwuji publish --actor <name>` updates the configured remote and local base. If they fail, use `ccwuji back-out --actor <name>` instead. |
| Repository | After publication, follow `next:`. Run `ccwuji after-publish <zone> --actor <name>` for each published zone to bring it onto the new base. |

Set the repository's landing rule when you [configure it](docs/reference.md). Running tests
and recording their results are separate steps. A clean merge is not a passing test. Before publishing, check
the configured destination and make sure the branch that will move is not checked out in another worktree.

## What is shared

Worktrees separate working files and indexes. **They are not sandboxes.** Worktrees in the same repository
share Git objects, refs and common configuration. An agent can still reach other files, tools, credentials and
network services allowed by its OS account. Use separate accounts or a sandbox for untrusted work. Git hooks,
formatters and signing programs can run with your permissions.

- **Repository:** Wuji keeps configuration and an operation log under `wuji/` in the common Git directory
  (`git rev-parse --git-common-dir`). It also writes worktree records, branches and refs under `refs/wuji/`.
  `ccwuji log` shows recorded operations. A local save is not a remote backup.
- **Snapshots:** Check `ccwuji status` for left-out files. Ignored files, build directories such as `target`,
  `node_modules` and `.build`, and size limits can affect what a snapshot contains. Don't rely on a snapshot
  as your only copy of excluded work.
- **Machine:** The `ccvcslib-git-slots-<user id>` directory in temporary storage coordinates Git processes
  across repositories for that user. **Do not delete it or its locks as trial cleanup.** A busy lock is a reason
  to wait for its owner, not to remove the lock. Installed skills, user settings and optional savings records
  can also outlive a repository.
- **Remote:** By default, `ccwuji publish` pushes the configured branch and its evidence refs together.
  `ccwuji backup` also writes remote refs. Check the destination first. Repository cleanup does not undo a push.

### Protect shared branches

`ccwuji init` does not install the guard. Before opting in, inspect `git config --show-origin core.hooksPath`
(no output normally means no override) and `git rev-parse --git-path hooks`. Use a hooks directory dedicated
to this repository. A global or system hooks path can affect unrelated repositories. If you already use hooks,
review [hook chaining](docs/reference.md#the-guard) before changing their location. With `--chain`, Wuji runs
the corresponding existing hook only after the guard allows the move. If the guard refuses, it runs no chained hook.

```sh
ccwuji guard install --actor you
ccwuji guard status --actor you
```

The `reference-transaction` and `pre-push` hooks run `ccwuji` from `PATH`. Keep that executable available to
every Git client using the repository. The guard helps prevent accidental changes; it is not server-side access
control and cannot protect against someone who can rewrite the hooks or Git state. See [Security](SECURITY.md).

## Remove Wuji

1. **Keep the executable installed.** Stop agents using the repository, inspect outstanding work and preserve
   anything you need. In each repository you want to detach from Wuji, run `ccwuji uninit --actor you`.
   This removes the repository's guard before removing Wuji worktrees, branches, hidden refs and local state.
   It does not remove the program or remote refs. If it refuses, follow `next:` and retry rather than deleting files.
2. **Check hooks before removing the binary.** Follow any instructions about chained hooks or `core.hooksPath`.
   `uninit` leaves globally shared hooks alone. Without guard configuration those hooks can refuse every ref
   update. Point this repository at its own hooks directory as instructed; do not remove shared hooks while any
   repository still uses them. Keep Wuji installed if any other repository still needs it.
3. **Remove optional skills and the program.** If you used `ccwuji install`, use `ccwuji uninstall` while the
   command is still available. For a separate package installation, use the matching method below.

| Installation | Removal |
|---|---|
| Homebrew | `brew uninstall ccwuji` |
| Shell installer | `sh install.sh --uninstall` with the inspected installer |
| PowerShell installer | `powershell -ExecutionPolicy Bypass -File .\install.ps1 -Uninstall` |
| Manual download | Remove the executable you placed. |

## Version and interfaces

Use `ccwuji --version` to identify the executable and its build commit. Use `ccwuji --help` for the available
commands and `ccwuji <verb> --help` for a particular command. For automation, see the
[command reference](docs/reference.md) for JSON output and exit codes.

<a id="4-why-try-it-what-we-measured"></a>

### Reading a review diff

`ccwuji rereview` shows what changed since the previous review. In a sample of 251 answers on our teams,
the median estimate was 444 tokens for the summary versus 7,625 for the Git diff it replaced, counting four
characters per token. This is a comparison of those outputs, not a guarantee about your repository.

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

## Documentation

- [Command reference](docs/reference.md) and [documentation map](docs/README.md)
- [AI starting point](AI_START_HERE.md) and [llms.txt](llms.txt)
- [Contributing](CONTRIBUTING.md) and [change log](CHANGELOG.md)
- [Report a vulnerability](SECURITY.md) · [MIT license](LICENSE)
