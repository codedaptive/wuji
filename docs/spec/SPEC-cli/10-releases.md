# WO-cli-10: add-release and releases (ADR 0131)

The two verbs of release lines. Every decision is land's (SPEC-land 15); cli parses the words, builds the real git
and Log, calls land, and renders the answer. Both run in any Wuji folder of the repository, change no folder's
files, take no lock, and refuse in a repository where Wuji is not set up, as every verb does (01).

## The words
- `ccwuji add-release (--feature | --major | --version <X.Y>) [--from <rev> | --from <role>=<rev>]...
  [--policy-at <commit>] [--dry-run] [--json] --actor <name>` opens or adopts one line.
- `ccwuji add-release --sample <name>` prints a sample policy (`develop-candidate` or `develop-only`) on stdout and
  runs nothing else; it needs no Wuji setup and no `--actor`. Any other word beside it is usage.
- `ccwuji releases [--json] --actor <name>` lists the lines. It is read only: no op, no fetch, no write.
- **The actor.** Neither verb is an agent verb, so `--actor` is required, as on every other verb (01 "Folder
  context", "Actor"). add-release's op records it, a dry run's included.
- **Usage, exit 2:** none or more than one of `--feature`, `--major` and `--version`; `--version` not `<X.Y>`
  (two whole numbers, no leading `+` or `-`); a bare `--from` given twice; `--from <role>=` given twice for one role,
  or naming a role the policy does not name (decided once the policy is read); `--policy-at` given twice; an unknown
  word or option; an unknown sample name. Each names the word, with the verb's usage line as next.

## Outcomes
| Exit | Outcome | When (SPEC-land 15) |
|---|---|---|
| 0 | `opened` | at least one branch was created in some store; with no `--from`, only when no unfinished plan is logged |
| 0 | `already-open` | every branch was present everywhere it was read; no ref written. An unfinished plan it met is recorded as finished |
| 0 | `dry-run` | `--dry-run` whose plan could run; with a refusal, the refusal's own exit and outcome |
| 2 | `no-release-policy` | no `.wuji/release.toml` at the policy commit |
| 2 | `bad-release-policy` | the policy breaks a rule, naming the key and the rule |
| 2 | `no-version` | `--feature` or `--major` with no current version |
| 2 | `no-tag-for-version` | a bare `--version X.Y` found no `vX.Y.*` tag and no branch of the line in any store |
| 2 | usage | the words above, or an unknown role |
| 3 | refused | a `--from` or `--policy-at` that names no commit: `"<word>" names no commit in this repository; nothing was read or written`, as `ccwuji promote` and `evidence` say it (06) |
| 3 | refused | no `--policy-at` and no origin branch (SPEC-land 15 "No origin branch"): `refs/heads/<origin> does not exist; nothing was read or written`, next `create refs/heads/<origin> or give --policy-at <commit>, then repeat`; for `releases` the same line, next `create refs/heads/<origin>, then repeat` |
| 3 | refused | `--feature` or `--major` and no `base` branch (SPEC-land 15 "No base branch"): `refs/heads/<base> does not exist; no line branch was read and nothing was written`, next `create refs/heads/<base>, or use --version <X.Y> --from <rev>, then repeat` |
| 3 | `pin-conflict` | the line record's branch does not contain the pinned id |
| 3 | `copy-conflict` | no line record holds the branch, and a copy diverges from the pinned id or is unrelated to it |
| 3 | `line-partly-open` | a run with no `--from` that has a branch left to write, and an unfinished plan, or no plan with some branch present and the line record not holding them all |
| 3 | `kept-changing` | three rounds each met a change |
| 3 | `policy-changed` | this version's last unfinished plan used another policy commit or remote order |
| 3 | `push-refused` | a remote refused a ref for a reason other than a stale check, with its words |
| 5 | `remote-unreachable` | a store could not be read, or a push failed and the read after it failed too |
| 5 | `push-failed` | a push failed and the read after it shows the line unchanged on that remote |

- **Several remotes:** each remote's result is listed; the exit is the worst, ordered 5, then 3, then 0.
- **Every refusal and failure** names what land named (the branch, both ids, the store, the key and rule, what was
  looked for and where), and its next is the pinned form SPEC-land 15 gives. land's lines saying where each role's
  id came from are report lines, printed in its words just before the next, in text only. The next itself is the
  pinned command alone, in text and in `--json`, so it runs as written. `no-version`'s next is `ccwuji add-release
  --version <X.Y> --from <rev>`. Like every next here, the printed form adds `--actor` (01 "Output").
- **`no-release-policy`:** the line `this repository has no .wuji/release.toml at <branch> (<id>), so add-release has
  no line names or remotes; nothing ran`; next `ccwuji add-release --sample develop-candidate > .wuji/release.toml,
  edit it, commit it to <branch>, then repeat`.
- **`push-failed`:** git's first stderr line as git wrote it, and what the remote holds now; no cause is named. Next:
  check that line and the remote, then the pinned form.

## Text
- **The plan first:** the version, each role's branch name and full start id, and the policy commit, then each store
  with each branch's state (`absent`, `created`, `present`, `stale`, `divergent`, or for a dry run `unknown until
  <remote> is fetched`), then what was created, or for a dry run what a real run would create. A
  `remote-unreachable` run that settled no start id (SPEC-land 15 "The plan, always given") prints no plan, and its
  next is the command as given.
- **`opened`'s and `already-open`'s next** is `ccwuji releases`, the read that tells whether the line is whole.
  How work then lands onto a line waits for Q-line-stores (SPEC-land 15 "Outside this order"), which will set this
  next.
- **A pinned run under a changed policy** adds land's line `the policy at <branch> (<id>) differs from --policy-at
  <id>: remotes now <list>`.
- **`line_whole_at_read` false** reads `a guarded branch on <remote> may have changed after the push began: read
  the line with ccwuji releases before treating it as whole`.

## releases
- **Text:** the same facts as its JSON, in the same order: the policy commit, then each line newest version first,
  with its version and whether it is whole, each role's branch name, and under it each store with the branch's id or
  `absent`. The layout is cli's.
- **Exits:** 0 with the list, an empty one included; 2 `no-release-policy` and `bad-release-policy`, with
  add-release's lines and nexts; 3 the missing origin branch, with the line and next in the outcome table above; 5 a
  git failure, a remote that cannot be read among them, as any git failure is (01 "Exit codes"). releases writes
  nothing, so a repeat is always safe.

## JSON
- add-release: {verb, ok, outcome, next, version, policy_commit, roles: [{role, name, start}], stores: [{store,
  reachable, branches: [{name, state, id}]}], created: [{store, name, id}], line_whole_at_read, reason}. `state` is
  as in Text, `unknown` only in a dry run. `reason` holds git's text for `push-failed` and `push-refused`, and is
  null otherwise. `reachable` is false only for the remote a `remote-unreachable` answer names (land's
  RemoteUnreachable {remote}), whether its first read failed or the read after a failed push did; it is true for
  every other store. It is not read from the store's write: a store not reached is one the run stopped before writing
  to, never one it could not read (SPEC-land 15 "Several remotes"), and a refusal before the reads leaves every store
  not reached.
- releases: {verb, ok, policy_commit, lines: [{version, whole, roles: [{role, name, stores: [{store, id}]}]}]},
  newest version first; `id` null where the branch is absent. `whole` is true only when the line record's one read
  holds every role's branch.

## Tests
- **ZUT:** the words and each usage refusal; the outcome table's exit mapping and the worst-of rule; each line's
  text and next; the JSON shapes.
- **End to end** (cli's own, the built binary on throwaway repositories with local bare remotes, `file://`):
  - a new line, then the same command again writing nothing (`already-open`);
  - no policy file: `no-release-policy`, exit 2, nothing read; a bad policy: `bad-release-policy` naming the key;
  - existing branches kept: `main`, `develop` and every existing line unmoved by every run below;
  - mixed state in the local copy with the line record holding the line: an absent sibling made, a stale one and a
    divergent one reported and not moved;
  - mixed state in the line record: an absent sibling made; a sibling not containing the pin, `pin-conflict`, nothing
    written in any store;
  - no line record holding the line: a local copy diverged from the pin refused; one behind it reported stale while
    the remote is made at the pin;
  - a line made earlier and moved on since: nothing written;
  - a pin on a line that has moved on, with a local copy diverged from the record but containing the pin: present,
    the copy divergent, nothing written;
  - `--dry-run` with a remote id this store lacks: unknown until fetched, no fetch, no write;
  - two runs at once from the start;
  - a remote without atomic push (`receive.advertiseAtomic false`): refused, the remote unchanged;
  - two remotes with the second failing, then a rerun that writes only to the second;
  - the plan rows of SPEC-land 15 "Tests", each through the binary;
  - `releases` listing a line, whole and not whole;
  - `ccwuji uninit` removing a killed run's scratch refs with Wuji's other refs.
- **Not end to end:** a second run, or a guarded sibling's change, landing between one run's read and its write
  needs a step inside the run, which the binary does not expose. land's ZIT holds both, over git-memory (SPEC-land
  15 "Tests"). SPEC-api's same-id guard cases prove on real git that a moved guard refuses the write.
