# ADR 0173: what remove keeps for a checkout

- Date: 2026-12-25
- Decided by: Designer-Wuji while Bob was away, on Orc-Wuji #27001 (folders, WO-folders-checkout), taking folders'
  pick, which Orc backed.

## What changed in the spec
- **SPEC-checkouts "What remove keeps for a checkout".** Wherever removing a request folder keeps a ref under
  `refs/wuji/dropped/<zone>/<request>/<op id>/` (a branch joined only by content, `--drop`, `--force`), removing a
  checkout keeps it under `refs/wuji/kept/<branch name>/<op id>/`: the branch tip at `branch`, the snapshot commit
  of `refs/wuji/checkout-snap/<branch name>` at `snapshot`.
- **SPEC-folders.** Forced remove names the checkout's kept refs. Under "Dropped refs are kept", sweep's extra refs
  accept `refs/wuji/kept/` as well as `refs/wuji/dropped/`, and sweep never takes one unasked.
- **SPEC-cli 05.** The `--force` row names the checkout's prefix. **SPEC-cli 09.** uninit names a kept ref before
  deleting it, as it names a dropped one. **SPEC-snapshot.** A kept checkout snapshot's ref.

## Why
SPEC-checkouts has `folder remove` take a checkout as it takes a request folder (ADR 0166), and `--force` promises
that nothing is lost (SPEC-cli 05). A request folder's kept refs are named by zone and request, which a checkout
does not have. The verbs that write `refs/wuji/dropped/` also leave with request and zone folders (ADR 0168).
Without a namespace of its own, a forced checkout's unjoined commits and snapshot would be reachable only through
the op log. `refs/wuji/kept/<branch name>/` is already where a checkout's save-push keeps the remote's earlier copy
(ADR 0162), so the namespace already means "a checkout's tip Wuji kept instead of losing". The op id keeps two
removals of a branch with the same name apart.

## Not chosen
- **Leaving the branch in place on `--force`.** Wuji made the branch (SPEC-checkouts `folder new`), and remove
  deletes what it made, as it does for a request folder. A branch left behind would also refuse a later
  `folder new` with the same name.
- **A namespace outside `refs/wuji/`.** Refs outside `refs/wuji/` belong to the caller, and Wuji writes none there
  (ADR 0168, ADR 0170). A caller that wants a copy to outlive `uninit` makes one itself.
