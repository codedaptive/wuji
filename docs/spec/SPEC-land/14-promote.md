# WO-land-14: promote, the one move of a protected branch

A protected branch (06 "Protected branches", ADR 0103) is a branch beyond the origin branch that guard.json lists,
such as a team's `candidate` and `main`. Publish moves the origin branch; promote moves a listed branch, and nothing
else in Wuji does. It moves the branch only forward, to a commit the caller names, and pushes it to the remote.

## promote(git, refs, protected, branch, commit, actor) -> Result<Promoted, PromoteError>
`Promoted` is `Moved {from, to, pushed}` when the local branch moves (`from` None when promote created it, so
`from` is never `to`), `Pushed {from, to}` when only the remote moves, the local branch already holding `commit`
(`from` the remote's old value, None when promote created the branch there), or `Held {to}`.
`PromoteError` carries NotProtected, NoCommit, NotForward {found, to}, RemoteDiverged {found, to}, PushNotRecorded
{op_id, pushed} (as publish's, 04 "A push not recorded"), PushRefused {refname, refusal} (the remote refused the
push for a reason other than its lease, and did not move), OpFailed(OpRecord) (step 2's apply answered Failed or
Repeated: nothing moved here), CheckedOut {branch, paths} (below, ADR 0157), and the op log's and git's errors. `actor` is the ops' actor, as restore_backup takes
it (08). The caller (cli) holds
lock `land`, has run oplog recover, and reads `protected` from guard.json (06): guard.json's names alone, never the
origin or integration branch, which guard install refuses to list. land checks no evidence here: the
evidence rule is the origin branch's (10); the caller proves the commit before it asks.
- **Before anything is written.** `branch` not in `protected`: NotProtected. `commit` resolving to no commit: NoCommit.
  Then the local value `old` of `refs/heads/<branch>` (absent when the branch does not exist) and the remote's value
  `found` of `refs/heads/<branch>` on `refs.remote` (absent when it has none), read into the private
  `refs/wuji/fetched` as publish reads its remote (04), which moves no guarded ref.
- **The local decision.** `commit` held by `old` (an ancestor of it, or `old` itself): no local move. `old` absent, or
  an ancestor of `commit`: the local branch moves `old -> commit`. Anything else: NotForward {found: old, to: commit},
  nothing pushed or moved.
- **The remote decision.** `commit` held by `found`: no push. `found` absent, or an ancestor of `commit`: a push of
  `commit` to `refs/heads/<branch>`, lease = `found`. Anything else: RemoteDiverged {found, to: commit}, nothing pushed
  or moved. Promote never pushes over a remote line that does not hold the branch's own: which line stands is a
  person's call.
- A push and no local move: `Pushed {from: found, to: commit}`; step 1 runs and step 2 does not.
- Neither a move nor a push: `Held {to: commit}`. Nothing is written, no op and no intent.
- Step 1, the push: one atomic gitio push_labelled, inside a remote intent opened through oplog's remote-intent entry
  point (WO-oplog-13), listing the remote ref's move `found -> commit`, so the guard's pre-push allows it (06). It is
  closed from the push's answer, as publish's is. A push refused because the remote moved since it was read is read
  again and judged as above: holding `commit` now, the push is done; otherwise RemoteDiverged, nothing moved. A push
  refused for any other reason (not a fast-forward, a hook on the remote, git's own words) is PushRefused, and step 2
  does not run.
- Step 2, the local branch: one apply_protected op, `old -> commit` (a fast-forward by construction, a creation when
  `old` is absent), with the branch in the protected list, so the guard's reference-transaction allows it under the
  op's intent (06). The op's kind is `promote`.
- **A repeat after a kill** finishes once. An open push intent of an earlier promote of this branch is settled
  from the remote first (Done when the remote holds its `commit`, else Failed), as publish settles its own; then the
  decisions above are made again from the values read, so a push that landed is not made twice and step 2 runs.
- **An attached checkout** (04 "An attached checkout of a branch that moves", ADR 0157). promote moves no folder.
  When the local decision moves the branch, promote makes 04's check for it after both decisions and before step 1,
  on every run, a repeat included. Any path: `CheckedOut {branch, paths}`, nothing pushed, no intent opened,
  nothing moved. A promote whose local branch does not move (Pushed, Held) makes no check.
- A protected branch is never moved backward or deleted by any path here, nor by undo or restore (SPEC-oplog: the
  caller's protected list holds it, SPEC-cli 01).

## Tests
ZUT: the two decisions from (old, found, commit, ancestry) as data: each of held, forward, created, not forward and
diverged, for the local branch and the remote, and the answer each pair gives (Moved, Pushed or Held).
ZIT (land), on a throwaway repository with a throwaway bare repository as the remote and the guard installed with
`protected` [candidate]: a first promote creates `candidate` here and on the remote; a forward promote moves both; a
promote of a commit `candidate` already holds is Held with no op written; a commit not ahead of it is NotForward with
nothing moved; a remote `candidate` moved apart is RemoteDiverged with nothing moved; a remote behind the local one, the
local branch already at the commit, is pushed forward to it and answers Pushed with the local branch unmoved; a kill between the steps, then a repeat, pushes once and moves the local branch; a
direct `git update-ref` and a `git push` of `candidate` are refused by the guard with nothing moved; undo of the
promote op is refused as a protected move backward.
RIT (Nagatha): with `ccwuji guard install --protect candidate --protect main`, `ccwuji promote candidate <commit>`
then `ccwuji promote main <commit>` move and push both, and a direct move of either is refused.
