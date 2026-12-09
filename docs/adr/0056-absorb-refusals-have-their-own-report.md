# 0056: absorb's refusals have their own report

- Date: 2026-12-08
- Decided by: Coord-cli's pick (#10822) on fix-forward vmpkkqly#1 (absorb/run_absorb.rs:88), taken by
  Designer-Wuji while Bob is away.
- Spec changed: SPEC-cli 02 `ccwuji absorb`: a next and an owner for each of join absorb's remaining refusals,
  and an exception to "every exit 3 is owned by this request". Then the line each exit 3 prints (Coord-cli
  #10839): join's error text gave join's advice ("make the zone folder first") beside absorb's next, so the
  lines are cli's own, worded as OwnMerge's line already was.

## Why
- The spec named no next for ZoneMissing, RequestMissing, the Replay refusals, Oplog Protected or OpFailed, so
  absorb reused join's refusal report. That report's next is the join verb, which is the wrong advice in a
  folder that is absorbing.
- A missing zone or a protected ref is not something the request can fix, so those two stay the zone coordinator's,
  as they are for join. A missing request ref or a commit replay refuses is the request's: saving the fix as its
  own commit gets around it, as it does for NothingToFold.
- OpFailed is a failed op, not a refusal, so it keeps join's exit 5.
