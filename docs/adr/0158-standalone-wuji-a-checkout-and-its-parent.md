# ADR 0158: standalone Wuji, contract C1: a sparse checkout and its parent

- Date: 2026-12-25
- Decided by: Bob, through creator #26310 (scope: "Wuji manages sparse checkouts, ancestry, saves, conflicts,
  immediate-parent merges and remote publication. No recursive advancement. Independent edits sharing dependencies
  should land in either order without full copies. ... Wuji must work without Dan or a live Ting.") and Director
  #26479 (three days, through 2026-12-28, to correct the product and deliver standalone Wuji; give Orc the first
  actionable contract now). The designer's acknowledgement (#26473): the team's own zones, work orders and landing
  workflow had been built into Wuji's model.
- Written by: Designer-Wuji.

## What changed in the spec
- **New: SPEC-checkouts.** A checkout is a sparse Wuji folder on a branch of its own whose record names one parent
  branch, any local branch, so checkouts nest to any depth. `ccwuji folder new <path> --parent <branch> --branch
  <branch> --paths <path>...` makes one on a new branch only. The agent verbs run in it. join moves only the parent
  (a fast-forward) or the checkout's own branch (a rebase onto the moved parent), never anything above. save takes
  every change in the cone; need widens it with no gap. A Wuji checkout on the parent follows the move; any other
  worktree attached to the parent refuses the move (ADR 0157's rule). init needs no origin, integration or remote,
  and the checkout verbs run with no config.
- **New: ACCEPT 06.** Two sparse checkouts sharing 100 dependency files land in either order with no clone and no
  full checkout; a nested checkout moves only its parent; an attached parent is refused; no answer gives test advice
  or names a zone, request or work order; no Dan, Ting or Jin on PATH.
- **Index rows** for WO-folders-checkout, WO-join-checkout, WO-cli-checkout and ACCEPT-6.

## Why
Wuji's model was the team's own process: a fixed ladder of protected, origin, zone, request and attempt, requests
named from work orders, and a landing workflow on top. Bob's scope is a standalone version-control tool. The smallest
change that delivers that scope on today's code is a folder whose parent is any branch, reusing the request folder's
make, cone, lock, replay, pause and resolve machinery with the parent given instead of derived from a zone.

## What did not change, and what comes next
- Zone, request and attempt folders and the landing verbs are untouched by C1. Later contracts in this window
  separate the guard's VCS protections from policy (evidence, review, batches), say which zone and landing behaviour
  leaves Wuji, and bring the commands, help, skill and README to the checkout model.
