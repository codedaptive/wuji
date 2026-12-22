# 0117: a request's squash takes only the commits origin lacks

- Date: 2026-12-21
- Decided by: Designer-Wuji, recording what land built at develop f7d24a55 (join #17155, Orc #17162), on Kong's
  finding szuvrmtn#3.
- Spec changed: SPEC-land 13 step 2; SPEC-join WO-join-2 (`replay_range_start_with_origin` is the one public form).

## Why
- **The case.** A request moved onto a newer origin starts its replay range at the later of its record's base and
  merge_base(zone tip, request tip). When that start lies at or below the merge base of the request tip and origin,
  the squash of one request took commits origin already holds, and showed them again as the request's.
- **The change.** The squash of one request reads its range with `replay_range_start_with_origin`, given the origin
  tip squash_bounds reads. Such a start moves past the merge base of the request tip and origin, so the squash takes
  only the request's own commits. Join already clips its replay the same way (SPEC-join WO-join-2).
- **Not chosen.** Keeping two public forms, with and without origin: nothing outside join calls the plain one, so it
  becomes join's own.
