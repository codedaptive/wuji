# ADR 0180: a checkout's absorb

- Date: 2026-12-25
- Decided by: Designer-Wuji while Bob was away, on cli #27966 (WO-cli-checkout-absorb). Recorded as an ADR on
  Orc #28023 (Kong's note that the spec change 919b5ad3d added a trait method with no ADR).

## What changed in the spec
- **SPEC-checkouts "absorb".** A checkout's own commits are first_parent_list(the record's base, the branch tip).
  Those the parent's tip holds are not rewritten; the rest take folds as a request's do. A checkout has no
  attempts, so there is no attempts check. The refusals name the parent and the branch, with no zone or request.
- **SPEC-join WO-join-10 "A checkout".** `absorb_checkout(git, log, parent_ref, branch_ref, base, tree, paths,
  actor)` runs absorb's steps with the parent's tip where the zone's tip is read. It takes no zone.
- **SPEC-api JoinOps.** A row for `absorb_checkout`, beside `absorb` and `join_checkout`.

## Why
SPEC-checkouts already listed absorb as a checkout verb, but join's absorb takes a zone and reads the zone's tip to
keep from rewriting commits a join already gave away. For a checkout, the branch those commits went to is its
parent. Passing the parent as a zone would put the zone back in a checkout's construction, which ADR 0175 rules
out. So the checkout gets its own entry point, as its join got join_checkout (ADR 0165). The request form stays as
it is and leaves with request folders.

## Not chosen
- Renaming absorb's `zone` argument to a neutral ref for both callers. That rewrites the request path, which is
  leaving, to serve the checkout path.
- Leaving absorb out of checkouts. The fold is VCS work on a checkout's own commits, so a checkout needs it as much
  as a request folder does.
