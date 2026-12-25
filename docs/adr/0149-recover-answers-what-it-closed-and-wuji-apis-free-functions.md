# 0149: recover answers what it closed when it stops, and wuji-api's two free functions

- Date: 2026-12-25
- Decided by: Designer-Wuji, while Bob was away (RD-away). The questions came from Orc-Wuji's fix-forwards:
  nqlzqkpl#5 (cli's wave 5 squash) and zsnptttk#57 (gitio's). On Bob's review list.
- Spec changed: SPEC-api (LogOps' recover row, LogMemory's recover, the wuji-api op log section, Tests) and
  SPEC-oplog (recover).
  - `LogOps::recover() -> Result<Vec<OpRecord>, RecoverStopped>`. `RecoverStopped { closed: Vec<OpRecord>, error:
    OplogError }` lives in wuji-types beside OplogError. `closed` holds the records recover appended for the intents
    it did close, in log order, and `error` is the first error, as before. recover_kind answers the same way.
  - SPEC-api names wuji-api's free functions check_restore_ref_names and read_ref_value, says why they live in
    wuji-api, and lists their zut.

## Why

- recover settles every intent before it answers, so on a foreign move it has already closed the others in the
  log. Answering only the error drops those records. Then verbs' lock helpers cannot report them, and the
  MOOT-aware mode's `recovery` event (SPEC-cli 01) misses intents that really closed. The record has to say what
  happened. The shape follows folders' RemakeStopped (what was done, and the error that stopped it), so one
  pattern serves both.
- The two free functions were built in wuji-api, but no line of the wuji-api section named them, though both Log
  and LogMemory call them. wuji-api is the lowest crate both reach that knows GitRefs, so they belong there (house
  rule 1). The spec now says so.

## What it implies

- One set: gitio (the trait and the type), oplog and oplog-memory (the impls and recover_kind), cli (verbs' lock
  helpers locked_act_waiting and locked_zone keep `closed` as their recovered records when recover refuses, and
  still answer the refusal), and land (read_origin_judged and push_guarded_origin take `error`).
