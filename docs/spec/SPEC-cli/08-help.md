# WO-cli-help: ccwuji help

`ccwuji help`, `ccwuji --help` and `ccwuji <verb> --help` print the verbs with one line each, and a verb's usage,
and change nothing. Models: `tm help` (each command's usage line); tessera's program help (one line per command;
`help <cmd>` runs `<cmd> --help`; tessera crates/cli-support/src/program_help.rs).

## The calls
- **The verb list:** `ccwuji help`, `ccwuji --help` and `ccwuji -h` print the program help.
- **One verb:** `ccwuji help <verb>`, `ccwuji <verb> --help` and `ccwuji <verb> -h` print that verb's help. `--help`
  or `-h` anywhere among a verb's arguments counts, up to a `--`: a `--` ends ccwuji's own words, so a `--help`
  after it is an argument (`ccwuji bisect ... -- <command> --help` runs the command with it; `ccwuji disk --
  --help` is not help and is answered as the verb answers that argument).
- **Help before a bad word:** a word that is not UTF-8 does not stop help. `--help` or `-h` before any `--` is
  answered as help, wherever among the verb's arguments the other word stands (01:24); without them, the not-UTF-8
  refusal stands. A word that is not UTF-8 in the verb's own place names no verb: it is an unknown verb, exit 2 with
  the verbs listed (01:22), `--help` or not, as `ccwuji <unknown> --help` is.
- **Changes nothing:** the shell answers help before anything else (config, folder context, lock, recover, snapshot).
  It reads no repository and writes nothing, so it works in any directory, inside a repository or not.
  `ccwuji save --help` in a folder with unsaved work saves nothing.
- Exit 0. `ccwuji help <unknown>` is exit 2 with the verbs listed (01:22). `ccwuji help` with more than one argument
  is exit 2.
- `--json`: one object {verb: "help", ok, outcome: "help", next, verbs: [{name, group, line, usage}]}, holding one
  verb's entry for a verb's help. `verbs` holds one entry per row the plain text prints, in its order: `folder`,
  printed in three rows across two groups, has three entries, each with its row's group, line and usage forms
  (Coord-cli #28533).

## The program help
The usage line `ccwuji <verb> [args] [--json] [--key <operation key>] [--actor <name>]`, then the verbs in four
groups. Each verb gets its usage and one line, in the words below. The last line is `next: ccwuji status` (01
"Output").

The group names and lines say what a verb does to folders, branches and remotes. They name no team role and no
workflow stage (standalone Wuji, contract C4, ADR 0166).

**Folder verbs (run in your folder)**
| Verb | Line |
|---|---|
| `status` | where you are: your branch, its parent, what you changed, whether the parent moved, anything conflicted, and the next step |
| `save "<sentence>"` | keep your work as a commit |
| `save-push ["<sentence>"]` | push your branch to the checkpoint remote and check it is there; with a sentence, save first |
| `join` | join your work into its parent branch; rebased if the parent moved |
| `resolve` | write the conflicted files into your folder with markers; run again when fixed |
| `need <path>...` | add paths to your folder |
| `undo` | take back your own last step |
| `absorb` | fold your unsaved fixes into your saved commits that last touched those lines |

**Making folders, publishing and upkeep**
| Verb | Line |
|---|---|
| `init` | write this repository's Wuji config |
| `folder new <path> --parent <branch> --branch <branch> --paths <path>...` | make a sparse checkout on a new branch from its parent (SPEC-checkouts) |
| `push <branch> [--remote <name>]` | push a branch forward to a remote under a lease and check it is there (SPEC-checkouts) |
| `folder remove\|widen\|narrow` | remove a folder; widen a folder for one run, then narrow it back to its recorded paths |
| `snapshot` | save the folder's state to its hidden ref |
| `disk` | disk use per folder, the store, and what a sweep frees |
| `sweep` | clear refs a sweep may drop, and idle build output with `--idle-days` |
| `log` | the operation log |
| `restore <op id> <ref>...` | restore refs from the operation log |
| `guard install\|status` | the git hooks that let only Wuji's own operations move the guarded branches; install's `--protect <branch>` lists a protected branch |
| `guard-hook <name>` | run by git's hooks, not by hand; a refusal is exit 3, and git stops the push or the ref update it was preparing |
| `backup`, `restore-backup <host>` | make a backup; restore from one |
| `add-release (--feature\|--major\|--version <X.Y>) [--from ...]... [--policy-at <commit>] [--dry-run]` | open a release line's branches from .wuji/release.toml, locally and on its remotes; it never moves an existing branch (ADR 0131) |
| `releases` | list the release lines found, locally and on the policy's remotes (ADR 0131) |

**Zone and landing verbs (they leave once every caller has cut over; SPEC-separation)**
| Verb | Line |
|---|---|
| `zone set <zone>=<path>[,<path>...]` | set one zone's paths, and the root files with `--root-file`, keeping the rest of the config (ADR 0115) |
| `folder zone\|restart\|request\|attempts\|keep\|drop\|refresh\|release` | make and refresh zone, request and attempt folders; keep or drop attempts; release a request from its partners |
| `overlap <zone>` | which open requests in a zone change the same files |
| `squash <zone> [--message <text>]` | make a zone's squash |
| `withdraw <zone> [--only <request>]` | withdraw a zone's squash, or one request's, before it lands |
| `would-merge <commit or change ID> [--with ...]...` | say whether it would merge into integration |
| `rereview <reviewed commit> <new commit>` | the diff since a reviewed squash |
| `land <commit> [--resolution <commit>]` | land a squash on integration; with --resolution, a conflicting one on a commit that resolves only its conflicted files (ADR 0083) |
| `commit-files <path>... [--message <text>]` | commit named files onto the zone, or onto integration inside a landing (its notes in verb_notes.rs say, among other things, that it is refused while a zone folder's index holds staged changes other than its own stopped run's, which answer same with next `git restore --staged -- <paths>`) |
| `back-out` | put integration back on origin |
| `publish [--no-push] [--catch-up]` | push integration to origin; with --no-push, move the local origin only |
| `publish-hotfix <commit> [--no-push] [--catch-up]` | publish one commit on origin's tip, outside the batch |
| `after-publish [<zone>] [--move <zone>]...` | bring zones onto the new origin |
| `promote <branch> <commit>` | move a protected branch forward to a commit and push it (ADR 0103) |
| `bisect <last pass> <failed> --timeout <s> -- <command>...` | find the first landing where the given command fails |

**Setup**
| Verb | Line |
|---|---|
| `install`, `uninstall` | place ccwuji and offer skill wiring; remove what install placed (07) |
| `uninit` | take Wuji out of this repository: the guard, its folders, branches, refs and state; refuses while any of them holds work found nowhere else (09) |
| `help [<verb>]` | this list, or one verb's usage |
| `--version` | the version and the commit (07) |

The install, uninstall and `--version` rows are listed once WO-cli-install is in the same build, the uninit row
once WO-cli-uninit is, and the add-release and releases rows once WO-cli-10 is (10-releases.md; whether they stay
in Wuji is Bob's, SPEC-separation). Help prints only verbs the binary has (Coord-cli #28533).

## The operator's flow: `ccwuji help operator` (ADR 0031, ADR 0166)
One documented flow, with a quick start as short as the folder verbs', so adoption needs nothing but git and
ccwuji. `ccwuji help operator` prints it, so the flow ships in the binary and matches the installed version.
It changes nothing and reads no repository, as every help does; `--json` is the usual report object (01) with
`next` "ccwuji init", the steps as its `lines` and `topic` "operator" in place of `verbs`. The text, in this
order, each step one command and one line on what it does:
1. Set up once: `ccwuji init --actor <you>`. Optionally `ccwuji guard install --actor <you>`, so only Wuji's own
   operations move the guarded branches.
2. One sparse checkout per piece of work, each on a new branch from its parent: `ccwuji folder new <path> --parent
   main --branch <name> --paths <path>... --actor <you>`. A checkout's own branch can be the parent of another.
3. In each checkout: make the change, `ccwuji save "<what it does>"`, then `ccwuji join`. Checkouts that share files
   join in either order; one whose parent moved is rebased, then joins.
4. Publish a branch: `ccwuji push main --remote <name> --actor <you>`. It pushes only forward, under a lease, and
   reads the remote back.
5. When something goes wrong: a step to take back, `ccwuji undo` in that checkout; a ref in the wrong place,
   `ccwuji log` then `ccwuji restore <op id> <ref> --actor <you>`; a command killed part way, run it again; another
   machine's work, `ccwuji backup` and `ccwuji restore-backup <host>`.
The last line is `next: ccwuji init`.

## The zone and landing flow: `ccwuji help landing` (until removal, SPEC-separation)
The flow `help operator` printed before ADR 0166, unchanged, printed by `ccwuji help landing` with `topic`
"landing", for the callers still on it. It leaves with the zone and landing verbs. The text, in this order:
1. Set up once: `ccwuji init --origin main --integration integration --remote origin --zone <zone>=<path>...
   --require-land approval --require-publish <label> --actor <you>`, then `ccwuji guard install --actor <you>`.
2. One folder per zone: `ccwuji folder zone <zone> <path> --actor <you>`.
3. One folder per piece of work, handed to an agent: `ccwuji folder request <zone> <request> <path> --paths
   <path>... --actor <you>`. The agent then runs only its agent verbs.
4. Review a zone's work as one change: `ccwuji squash <zone> --actor <you>`; read it; `ccwuji evidence add approval
   <change ID> --actor <you>`.
5. Land it: `ccwuji would-merge <change ID> --actor <you>`, then `ccwuji land <commit> --actor <you>`.
6. Record the evidence, publish: for each label your publish rule names, `ccwuji evidence add <label> <commit>
   --actor <you>`; `ccwuji publish --actor <you>`; `ccwuji after-publish <zone> --actor <you>`.
7. When something goes wrong: a landing to take out, `ccwuji back-out --actor <you>`; a ref in the wrong place, `ccwuji log`
   then `ccwuji restore <op id> <ref> --actor <you>`; a command killed part way, run it again; another machine's
   work, `ccwuji backup` and `ccwuji restore-backup <host>`.
The last line is `next: ccwuji init`.

The program help's last group lists `help operator` with the line "the operator's flow: checkouts, joins, publishing
and recovery", and `help landing` with "the zone and landing flow, until it leaves"; in `--json` each entry's `usage`
is empty (`[]`), since each is a topic of `help`, whose own usage line covers it. The tables above gain one row `evidence add|list` (landing
group, after `publish-hotfix`: "record that a piece of evidence holds for a commit; list a commit's evidence and
what the rule still needs") and `stats` (upkeep group, last in it: "how often requests needed paths outside their own, and the tokens saved").
The program help's lines about tokens saved say the line is off unless switched on, and name the three switches in
the order SPEC-cli 01 reads them (`CCWUJI_TOKENS_SAVED`, `savings_line` in the user config file, `CODETEAM_SESSION`),
that every answer is recorded whatever they say, and that `ccwuji stats --since <when>` sums the record (ADR 0090).

## A verb's help
The verb's usage lines: the forms the shell already holds for it, as today's usage refusal prints after `next:`, one
line per form (folder, guard). Then the verb's line from the tables. Then the verb's notes, when it has any
(src/help/verb_notes.rs: squash's `--message` and its two misread shapes, squash's `--fix <request>` (fold a joined
fix into the squash that is out) and `--without <request>...` (squash the rest, the named requests held back;
ADR 0050) and `--only <request>` (squash one request alone under its own ref, to land without the zone's squash;
withdraw takes it too; ADR 0101), publish's `--no-push` and `--catch-up` (push the local origin's never-pushed commits with the batch when
the remote is behind it, leasing at the remote's value; a remote that has moved apart is still refused; ADR 0059),
folder's restart and refresh, would-merge's `--with` (its full usage form stays in the usage line, the table term is kept
short so bisect stays the longest)): lines a reader of the usage would otherwise get wrong, kept out of the tables and
the usage forms so `ccwuji help` and the usage refusals stay as they are. `--json` help carries no notes. The last
line is `next: ccwuji status`.

## Tests
- **ZUT:** argv to the help decision (which forms are help, which are exit 2); the program help's text and each verb's
  help text as data; the `--json` object.
- **RIT (Nagatha, cli_rit):** with the built binary:
  - `ccwuji help`, `ccwuji --help` and `ccwuji resolve --help` outside any repository: exit 0;
  - `ccwuji save --help` in a request folder with unsaved work: exit 0, nothing saved, no op written;
  - `ccwuji help nosuch`: exit 2.
