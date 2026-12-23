# 0128: ccwuji save-push puts the request branch on the remote

- Date: 2026-12-23
- Decided by: Bob, relayed by creator: approved for building now, with the name `ccwuji save-push`. Bare `ccwuji save`
  stays local. The spec lines below are Designer-Wuji's, written while Bob was away (RD-away), on Orc-Wuji's request.
  On Bob's review list.
- Spec changed:
  - SPEC-cli 02 "ccwuji save-push": a new agent verb, for request folders only, taking save's arguments. It runs
    save unchanged, then calls land push_checkpoint with the request branch and the tip the save left.
    - Exit 0 only when the remote holds that commit, read back after the push: `pushed` or `already-done`.
    - Exit 5 when the remote could not be reached or git's push failed, and when the read-back finds another id.
    - Exit 3 when the remote branch holds work this branch does not have (diverged), and when the remote refused
      the push.
    - The local commit always stands. A repeat with nothing changed pushes the same commit and makes none.
    - Refused in an attempt folder.
    - JSON `push` {remote, ref, id, remote_id, state}.
  - SPEC-land 08 "push_checkpoint": the decision and the push.
    - It settles any open save-push intent for the ref, then reads the remote's id R.
    - When R equals the tip, it is already there and nothing is pushed.
    - It pushes with a lease when R is absent, when R is an ancestor of the tip, or when R is an id this
      repository's op log once moved the request branch to.
    - Otherwise R is Diverged, and nothing is pushed.
    - The push runs inside a `save-push` remote intent, closed from a second ls_remote.
  - SPEC-cli 01 lists save-push among the agent verbs. 08 help and the skill's table (07) carry its line.

## Why
- **The verb says it pushes.** Bob's words, relayed: the command itself must make the remote push obvious,
  whatever version control sits under it. A `save` that sometimes pushed would hide that. So the push has its own
  verb, and Dan's lifecycle checkpoints and an agent's own checkpoints both call it. There is one push path.
- **The config's `remote`, no new key.** Bob asked for the request branch on "the configured remote". The config
  already names one remote, and publish uses it. The guard's pre-push already allows any ref there that is not the
  origin or integration branch. A second key would add a setting nobody asked for. Save-push is its own verb, and
  bare save never pushes, so no key is needed to switch pushing on.
- **The lease, and the request's own old checkpoint.** Bob: no overwriting divergent remote work. git's lease does
  that, with no bare force. A join that rebased replays the request's commits, so its tip no longer contains the
  last checkpoint. A push that refused anything that is not a fast-forward would then refuse every checkpoint after
  a rebase, and the request could never be backed up again. That checkpoint is an id Wuji itself put on the request
  branch, which the op log records, and its work is in the replayed commits. Replacing it loses no one's work. An
  id Wuji never put on the branch is someone else's, and it is never overwritten.
- **land holds the decision.** cli holds no version-control logic (SPEC-cli index). backup, publish and promote
  push from land through the same remote intents, so push_checkpoint sits beside backup (house rule 1).
- **No local-only success.** Bob: success means the remote is verified. So exit 0 needs the read-back, and a push
  git reports as made but not found on the remote is exit 5.
- **The retry.** save already writes nothing when the folder equals HEAD, so a repeat reaches the push with the
  same tip. No new key or state is needed to avoid a second commit.

## Not chosen
- **Pushing from bare `ccwuji save`, switched on by a config key.** Bob ruled the name: save stays local.
- **A plain push with no lease.** It refuses every checkpoint after a rebase.
- **A forced push.** It overwrites whatever is on the remote, someone else's work included.
- **Pushing try branches from attempt folders.** Bob asked for the request branch. An attempt's kept work reaches
  the request branch through keep, and the request's next save-push carries it.
- **Deleting the remote branch when the request ends.** Bob: ordinary remote branches. Clearing them is not part
  of this change.
