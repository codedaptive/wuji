# 0127: uninit clears dead locks through oplog's clear_dead_locks

- Date: 2026-12-23 (the spec lines were written the same day, zone/orc a3ac359be and 9a1e5a7d6)
- Decided by: Designer-Wuji, while Bob was away (RD-away), for cli's uninit leftover order (SPEC-cli 09 step 4),
  after Orc-Wuji withdrew the plan to settle the locks in folders' remove_every_folder. Recorded on a fix-forward
  finding from the orc squash's review. On Bob's review list.
- Spec changed:
  - SPEC-oplog "clear_dead_locks": `oplog::clear_dead_locks(common, held, pids) -> Result<Vec<String>,
    LockError>`, and its store twin `clear_dead_locks_in(store, held)` under the wave 2 store-form rule. It judges
    every lock file in `<common>/wuji/locks/` that the caller does not hold, as a taker judges a holder. A dead
    holder's lock is removed with its takeover and reap guards and its wait tickets. A live holder or a live ticket
    is LockError::Held, with nothing removed. A reap guard is judged by its own record. It writes no op record and
    takes no `oplog` lock. Ok holds the removed file names, sorted.
  - SPEC-cli 09 step 4: before deleting Wuji's state, uninit runs it over every lock it does not hold. A live
    holder is exit 4, with steps 1 to 3 standing. The no-config `nothing` path runs it too.

## Why
- **uninit deletes the state the locks live in.** A lock file under `<common>/wuji/locks/` is either a live
  holder's, which uninit must not pull from under it, or a dead process's leftover, which nothing will ever clear
  once the state folder is meant to be gone. uninit has to tell the two apart before it deletes anything.
- **Only oplog can judge a lock by its file.** The file names (lock_file_name), the takeover and reap guards, the
  wait tickets and the rules for a dead or live process are all oplog's. A cli that judged them itself would copy
  oplog's rules, and the two would drift (house rules 1 and 2). So the judgement is one public oplog function, and
  cli only calls it.
- **Two differences from a take.** No later taker comes, since the state is deleted next. So a reap guard is judged
  by its own record, where a take refuses on a crash-left guard. And no op record is written and no `oplog` lock
  taken, since the log is deleted after this.
- **The store twin.** Every public oplog function that takes `common` has an `_in` twin over the store (SPEC-oplog
  "The store forms"), so its tests run on the stand-in.

## Not chosen
- **Settling the locks in folders' remove_every_folder.** Orc's plan, withdrawn: recover closes the intent Done
  before uninit reaches it, so remove_every_folder would find nothing to settle.
- **Deleting the locks folder outright.** A live holder would lose its lock while it still writes, so two
  processes could each believe they hold it.
- **Refusing on any lock file.** A dead process's leftover lock would then block uninit for good, and the only
  way out would be deleting it by hand.
