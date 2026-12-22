# 0118: a land follows an origin that moved outside Wuji

- Date: 2026-12-22
- Decided by: Designer-Wuji, while Bob was away (RD-away), on creator #17399 (Dan's land) through Orc #17400. Held
  for Bob's review.
- Spec changed: SPEC-land 03 ("Fresh after origin moved").

## Why
- **The case.** When origin moves without Wuji, such as a hotfix pushed by hand or another tool's publish,
  integration stays behind. land_batch_checked then finds integration off origin with no landing state and refuses
  it as NoLandingState. Only plain git could move integration, and the guard refuses that (SPEC-land 06), so
  landing stalled.
- **The change.** With no landing state and integration a strict ancestor of origin, land treats the batch as
  Fresh on origin. Its one op moves integration from where it stood to the landed target. This is the same
  follow that `ccwuji publish-hotfix` already makes when no landing is in flight (SPEC-land 11,
  integration_followed). A diverged integration is still refused.
- **Not chosen.** A separate verb (`ccwuji integration follow`, Orc's recommendation). It adds a step that every
  land after an outside move would need first. The land that needs integration on origin can make the same
  forward move itself, under the same lock and op.
