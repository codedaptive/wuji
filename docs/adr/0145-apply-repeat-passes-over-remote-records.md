# 0145: apply's repeat check passes over remote-marked records

- Date: 2026-12-24
- Decided by: Designer-Wuji, while Bob was away (RD-away), on Coord-oplog's question from a review finding on
  apply_protected_in (crates/oplog/src/protect). On Bob's review list.
- Spec changed: SPEC-oplog WO-oplog-1's apply step 1 and apply_protected_with_step's repeat line count only done
  records without a remote mark. WO-oplog-2's "A remote-marked record is not a step here" names apply's repeat
  check among the readers that pass over them, with one more ZIT case.

## Why
- **A remote record is never an earlier run of a local op.** A remote intent and its close record a move on a
  remote, and no ref in this repository moved (ADR 0136). apply's repeat check asks whether this op already ran
  here. A done remote record with the same key cannot answer that, so taking it as one would answer Repeated and
  move nothing for an op that never ran.
- **It finishes ADR 0136's rule.** ADR 0136 named undo, moved-since and restore as the readers that pass over a
  remote mark. apply's repeat-by-key check is the same kind of reader and was left unnamed. The case needs one key
  shared by a remote op (a save-push, a backup) and a local one, which no caller makes today, so nothing built
  changes behaviour on today's keys.
- **The remote side keeps its own check.** A remote intent's repeat is decided by remote_intent_verdict over the
  marked log (wave 4), which this does not touch.
