# ADR 0162: standalone Wuji, contract C3: publishing a branch without evidence or batches

- Date: 2026-12-25
- Decided by: Bob's scope through creator #26310 ("remote publication"; no recursive advancement; Dan owns workflow)
  and Director #26479 (the standalone contracts), under ADR 0158. Written by Designer-Wuji while Bob was away.

## What changed in the spec
- **SPEC-land 08.** push_checkpoint becomes push_branch(git, log, remote, PushPlan {kind, refname, tip, kept}). The
  request-branch check goes; the caller names the intent kind and the kept-ref prefix. `kept` None is a fast-forward
  only, with one new answer, RemoteAhead: the remote already contains the tip, and nothing is pushed. The guard lets
  the push pass by its intent (ADR 0160). LandOps gains push_branch (SPEC-api).
- **SPEC-checkouts "Publishing a branch".** save-push in a checkout pushes its own branch, keeping a rewritten copy at
  `refs/wuji/kept/<branch>/<old id>`. New `ccwuji push <branch> [--remote <name>]` publishes any local branch,
  fast-forward only, with a lease and a read-back, to `--remote` or the config's `remote`. Orders WO-land-push-branch
  and WO-cli-push.
- **SPEC-cli 02.** save-push runs in a checkout too, and calls push_branch; its request answers, lines and JSON are
  unchanged.
- **ACCEPT 06** gains case 6: the parent published to a bare remote, a repeat, and a diverged remote left as it is.

## Why
- push_checkpoint already did what remote publication needs: settle an interrupted push, read the remote, push only
  under a lease, read it back, and never overwrite another writer's commits. Only its request-branch check and its
  zone-named kept refs tied it to the workflow. Generalizing it keeps one home for the push (house rule 1).
- publish and promote carry evidence, batches, a landing state and the integration branch, which are policy (ADR
  0160, SPEC-separation). A standalone user needs a branch on a remote, read back, and nothing more.
- A parent is never rewritten by Wuji (joins move it only forward), so push is fast-forward only. A remote already
  past the tip has published everything the branch holds, so that answer is exit 0.

## Not chosen
- **Taking a remote's commits in** (fetch and fast-forward the local branch). It is not in the scope, and moving a
  local branch from a remote would need its own attached-checkout and guard rules. The user fetches with git.
- **Pushing into a guarded origin through the origin's own op log** (ADR 0121's in-origin step). That is publish's
  landing machinery. A guarded remote judges the push with its own hooks.
