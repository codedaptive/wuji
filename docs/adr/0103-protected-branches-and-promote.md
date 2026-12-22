# 0103: protected branches, and promote, their one move

- Date: 2026-12-12
- Decided by: asked for by Dan's land (#33157, through creator #15201 and Orc #15202); creator #15209 ruled that it
  waits on no one's approval, being Dan's own spec (Dan SPEC v5.5 §12 step 3). The design is Designer-Wuji's, while
  Bob is away (Orc #15211), and is on his review list.
- Target: 1.1.0 (rule 17: a new feature).
- Spec changed: SPEC-land 00-index (the protected branches; WO-land-14), 06-guard ("Protected branches"; the guarded
  branches; the refusal's next; the tests), 14-promote (new); SPEC-cli 01 (the protected list), 06 (`guard install
  --protect`, `--protect-none`, `guard status`'s line; the `ccwuji promote` row), 08 (the help table).

## Why
- **The need.** Dan's teams keep three branches: `develop`, which the landing publishes, then `candidate` and
  `main`, which the publisher moves forward after validation. Dan SPEC v5.5 §12 step 3: "The repository's guard
  refuses any other move of `main` or `candidate`". Wuji's guard held only the origin and integration branches, so
  anyone could move `candidate` or `main` by hand.
- **The list lives in guard.json, set by `guard install --protect`.** It is the guard's to enforce, and the hook
  reads guard.json already. Dan's land calls `ccwuji guard install --protect CANDIDATE --protect MAIN` (Orc #15207),
  so that is the flag. Given, the names replace the list; given neither flag, a repeat install keeps it, so
  re-installing for a chain never drops a branch's protection without anyone saying so. `--protect-none` empties it.
  init takes no such flag: it writes config.json, and its next is `ccwuji guard install`.
- **A guard needs a way through: `ccwuji promote <branch> <commit>`.** Publish moves only the origin branch, from
  integration, so a protected branch needed its own move, made under an op-log intent the guard can check, as
  publish's is. One verb serves both of Dan's steps: Dan's `promote` (develop's commit to `candidate`) and Dan's
  `publish` (`candidate` to `main`) each call it with their branch and commit. It moves only forward, creates a
  listed branch that does not exist yet (under its intent, so no setup dance is needed before the guard holds it),
  and pushes. A remote that has moved apart is refused, as publish refuses one: which line stands is a person's
  call.
- **No evidence check on promote.** Wuji's evidence rule is the origin branch's. Dan checks its own records before
  it calls promote (a G9 pass, the release build); a rule for protected branches can be added later, and is on the
  review list rather than built now.
- **The protected list also guards undo and restore.** The cli's list of refs never moved backward now holds the
  listed branches, so an undo of a promote is refused as a backward move.
- **Not built.** A `--no-push` form (Dan always pushes); moving folders (promote moves the ref only, as a
  checkout following a protected branch is best detached); a way back for a listed branch (integration goes back to
  origin on a back-out; a protected branch never goes back).
- **Kong's review of the squash (#15221), fixed forward the same day.** A promote whose local branch already holds
  the commit but whose remote is behind pushes and moves nothing here: it answers `Pushed {from, to}`, outcome
  `pushed`, `from` being the remote's old value, so `Moved` always has `from` unequal to `to`. SPEC-land 10's opening
  says evidence guards the origin branch alone; SPEC-oplog's protected list and 06's install heading name the
  protected branches.
- **Settled while land and cli built it** (Orc #15273, Coord-cli #15276, Kong #15288; SPEC-land 14, SPEC-cli 01 and
  06). promote takes an `actor`, the ops' actor, as restore_backup takes it. A push the remote refuses for a reason
  other than its lease is PushRefused, exit 3, in publish's words for why, with the branch not moved here: the
  remote's to clear, as publish's is. Step 2's apply answering Failed or Repeated is OpFailed, exit 5, as join's
  OpFailed is, and a repeat reads the values again. In the op log's protected list a guard-listed branch's `by` is
  `Wuji guard.json protected`, beside the origin's `Wuji config origin_branch`; promote is given guard.json's names
  alone, so the origin and integration branches are NotProtected.
