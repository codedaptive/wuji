# 0131: ccwuji add-release opens release lines from a tracked policy

- Date: 2026-12-24
- Decided by: Bob, who approved the joint release-line contract v0.13 and this ADR "as presented" on 2026-12-24,
  through creator. Proposed by Designer-Wuji with ccvcslib's designer. Director-Wuji and Director-Ccvcslib reviewed
  the drafts.
- The record: the joint contract between Wuji and ccvcslib, v0.13 (sha256 `f9f289981c54…26eb`), and ccvcslib's ADR
  0101, "release lines need no new ccvcslib question" (sha256 `c27e1911c06e…5b9c`). The spec below is the contract's
  Wuji half, written as Wuji's spec.
- Spec changed:
  - SPEC-land 15 (new), WO-land-15: the policy, numbering, the pin and copy states, the writes (absent branches
    created, present ones guarded with their own id, one local transaction, one atomic push per remote), at most
    three rounds, a failed push and the read after it, the plan in the op log, the answer, discovery, the tests.
    SPEC-land 00's table and its lock rule name it.
  - SPEC-cli 10 (new), WO-cli-10: the verbs `ccwuji add-release` and `ccwuji releases`, their words, outcomes, exit
    codes, text, JSON and end-to-end tests. SPEC-cli 00's table and 08's help list name them.
  - SPEC-api "The contract suites": two same-id guard cases, a guard beside a create locally and on a remote.
  - No gitio method and no ccvcslib question is added.

## Why
- **Bob asked for it.** A product needs maintenance on one line and feature work on the next at once. A Wuji user
  should establish existing lines and open new ones without Dan and without hand-written git. Wuji owns a line's
  intent. ccvcslib owns the ref mechanics, and its charter keeps the line's meaning out of the library.
- **`--feature` on 3.2.4 opens 3.3.x.** A feature moves the second number. Establishing the line that holds 3.2.4 is
  `--version 3.2`'s job, so each flag does one thing, and no flag makes another line as a side effect.
- **A pin holds by containment, not equality.** A line moves on after it is made, so a pin asks only that the line
  record's branch holds the revision. Two copies that diverged can both contain the pin, so the pin is judged on the
  line record alone, and each copy against the line record's id.
- **The plan is pinned:** the version, each role's start id and the policy commit. Without the pin a retry would
  number again, and after a moving `base` it would read other names or remotes. Every failure's next carries the
  pinned form, so a rerun finishes the line the first run planned.
- **No version, no guess.** `--feature` and `--major` count from the current version. With none, the run is refused
  before reading any of the line's branches, and its next is `--version <X.Y> --from <rev>`.
- **The policy is found from the landing branch, never from `base`,** since `base` is named inside the policy.
- **The remote order is the policy's alone,** and a retry is checked against the op log's last unfinished plan. A
  changed policy commit or remote order is refused unless the new policy is pinned by hand. A refusal is never
  recorded as a plan, so refusing again and again never makes the new policy the plan without consent.
- **A rerun with no `--from` keeps the first plan's pins.** The line record and the local copy are both branches
  that work can move after a failed run, so neither replaces a plan's id. The plan is checked before any shortcut,
  even when the line record holds every branch, so a record rewritten after a partial publication is never copied
  to the next remote. A run that finds every branch everywhere records the plan finished, so a whole line is never
  refused later for a policy change. The first-ever line, with no plan and no branch anywhere, is never refused.
- **A conflict found late stops what is left and undoes nothing,** as ccvcslib's ADR 0101 says.
- **No write certifies a whole line.** On a remote, git checks an unsent guarded sibling's lease only against the
  push's advertisement, so a sibling deleted after that is not caught (checked on git 2.54). add-release reports
  what it created and what it only guarded. A line is treated as whole only from `ccwuji releases`.
- **After a failed push, a read gives the remote's state, never the cause.** An unchanged remote does not prove that
  atomic push was refused; a lost connection, a refused login or a hook leave it the same. Atomic publication is
  required, with no ref-by-ref fallback.
- **A tracked policy.** Bob specified a config file in the repository, so every clone and Dan read the same names,
  roles, base and remotes. Credentials and URLs stay in each clone's git config.
- **It stands under either answer to Q-line-stores.** add-release creates and publishes refs and changes nothing
  about where a store lands. Retargeting the landing pair, the guard and the zones is the line switch, held with
  Q-line-stores.

## Calls made in writing the spec
The contract left these open; Designer-Wuji settled them in the spec, and they are on Bob's review list:
- add-release takes no lock, unlike every other land verb: every write checks first, as the contract says.
- "A remote this clone has" is read with GitRemote remote_push_urls answering at least one URL.
- The policy's `version` must be 1, and an unknown key is `bad-release-policy`.
- A `--from` or `--policy-at` that names no commit is exit 3, "names no commit", as promote and evidence say it.
- A dry run whose plan could run has outcome `dry-run`, exit 0.
- `opened` and `already-open` give `ccwuji releases` as next, until Q-line-stores sets it.
- `releases --json` has the shape SPEC-cli 10 gives.
- The record of a run in the op log has the form land chooses over LogOps, holding what SPEC-land 15 lists.
- Amended 2026-12-24, from cli's preflight:
  - A dry run records one op, ending `dry-run`, with no ref move, as the contract records it. "Writes nothing" means
    the repository's refs and objects, never the op log's history.
  - A run that writes no ref records its op through an apply with no moves. Two SPEC-api cases prove that on gitio,
    git-memory and the log.
  - land knows a commit is missing when reading it here fails. It then fetches it once and reads again, and never
    judges git's text. RemoteUnreachable rests on GitError::is_unreachable (WO-gitio-push-unreachable).
  - Both verbs take `--actor`, required as on every verb that is not an agent verb (SPEC-cli 01). add-release's op
    records it.
  - A second run, or a guarded sibling's change, landing between a run's read and its write is tested in land's ZIT
    only. The binary exposes no step inside a run, and SPEC-api's same-id guard cases prove the refusal on real git.

## Not chosen
- **One `--from` for every branch only.** Wuji's own repository needs develop-1.3.x from `develop` and
  candidate-1.3.x from `candidate`.
- **Numbering from the newest line found.** A retry after a partial run would then open the next line by mistake.
- **A Wuji-kept list of lines, or a `refs/wuji/lines/` namespace.** A list can drift from the refs, and hosts may not
  publish or show a private namespace. The refs are the only record.
- **A read after every successful push.** It would prevent no error the next run does not already catch.
- **Renaming or deleting branches in add-release.** That is the line switch, and deleting a remote branch is held
  for Bob.
