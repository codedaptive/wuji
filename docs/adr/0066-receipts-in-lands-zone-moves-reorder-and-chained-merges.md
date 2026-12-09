# 0066: receipts in land's zone moves, its reorder and its chained merges

- Date: 2026-12-08
- Decided by: land #11314, its four picks taken. Written by Designer-Wuji while Bob is away.
- Spec changed: SPEC-land 01 (would_merge_with's steps; the settling forms), 05 "Receipts", 11 after_hotfix, 12
  the reorder and its tree check.

## Why
- **The spec named only squash, would_merge and landing.** SPEC-join's list of the merges that take receipts
  includes after-publish and replay_mapped_by_id, but SPEC-land said nothing for after_publish, after_hotfix,
  squash_part's reorder or would_merge_with. Each is a replay or a chain of merges, so ADR 0064 decides the side:
  each step settles to the side it is made onto, starting at origin for a zone move and at the integration tip for
  would_merge_with, which then still predicts successive lands exactly.
- **A zone move reports its own settles.** after_publish and after_hotfix answer one ZoneMove per zone, and the
  paths settled belong to that zone's replay, so each ZoneMove carries its own list.
- **The reorder's tree check skips settled paths.** squash_part puts the zone's own commits in a new order and
  refuses unless the new tip's tree equals the old one. Two commits that both rewrite a receipt conflict when their
  order changes; refusing those would make holding a request back fail on nearly every zone, which is the fault
  receipts were added for. A settled receipt can differ from the old tip's, since its tool rewrites it after every
  move; every other path is still checked.
- **Twins, then one form.** land adds `_settling` forms taking join's Receipts and answering Settled<T>, as join's
  make_partner_merge_settling does, so cli builds unchanged while it moves to them. The old forms pass a matcher
  that matches nothing; once cli calls the settling forms they have no caller and are removed, as dead code is.
