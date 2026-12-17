# 0106: a hotfix from a clone into a guarded origin is written in the origin

- Date: 2026-12-17
- Decided by: Designer-Wuji, on Dan's report (creator #15451, Orc #15452), while Bob is away; on his review list.
- Spec changed: SPEC-land 11 (step 1 into a guarded origin on this machine; PushRefused; HotfixJudged; the ZIT),
  SPEC-land 10 (the push's exception), SPEC-cli 06 (publish-hotfix's PushRefused and held-lock answers).

## Why
- **The case.** `ccwuji publish-hotfix` from a clone whose origin is itself a Wuji repository with the guard
  installed failed with "git failed while reading or pushing to the remote". Its atomic push carries
  `refs/wuji/evidence/...`, and the origin's reference-transaction guard refuses it: only Wuji's own op creates a
  record. The branch would be refused too: a guarded origin branch moves only under an intent in that
  repository's own op log, and the clone's intent is in the clone's.
- **So pushing the branch alone is not enough.** The origin's guard is right to refuse both, and Wuji has to act
  in the origin as its own op: the objects go over as plain incoming refs, which the guard allows, and then, under
  the origin's `land` lock, the origin's `evidence-fetched` ops create its records (the same op catch-up uses) and
  one op moves its branch, which the origin's guard then judges by the origin's own rule.
- **What "in the origin" means.** Only a repository Wuji can open: a path or a `file://` URL. A remote over ssh or
  https cannot be written into; it is pushed as before, and a guarded one there refuses. Making that work would
  mean Wuji running on the server, which is not in the spec. Its refusal is no longer the bare "git failed": it is
  PushRefused, naming the ref and the remote's reason, as promote's already is.
- **Not land's first pick** (Coord-land #15456): the clone pushes its evidence under `refs/wuji/incoming/`, and the
  origin's guard lets the branch through on it and promotes the records. That would make the guard, a hook inside
  git's ref transaction, write refs of its own while the transaction it judges is still open; records would stand
  even when the push then aborts; and the guard would accept a branch move with no intent in the origin's op log,
  the one rule it has. It would also reach origins over ssh, which this does not; that stays out until it is
  asked for. Here Wuji judges the origin's rule itself before its op, so its refusal names the missing items
  without reading a hook's output; the hook's stderr is carried only for a remote Wuji cannot open.
- **Scope.** Only the hotfix. publish's batch push (SPEC-land 04 step 1) has the same shape and would meet the same
  refusal from a clone of a guarded origin; it is not changed here and is on the review list.
