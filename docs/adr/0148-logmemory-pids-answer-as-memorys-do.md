# 0148: LogMemory's pids answer as Memory's do, and find_done_record does not move

- Date: 2026-12-25
- Decided by: Designer-Wuji, while Bob was away (RD-away). The questions came from Orc-Wuji's fix-forwards on oplog's
  wave 5 squash (umpyuyno#1 and #2). On Bob's review list.
- Spec changed: SPEC-api (wuji-types wave 5, oplog-memory's LogMemory and Memory) and SPEC-oplog wave 5.
  - find_done_record leaves the list of items that move to wuji-types. It did what wave 4's find_done_in does, so
    oplog deletes it and its callers call find_done_in, as the code already has it.
  - LogMemory's "What a test can set" names `set_pid_state(pid, PidState)`.
  - LogMemory's probe starts as Memory's does: its own pid (1, the pid its held locks name) is alive, and a pid the
    test did not set is Dead. Memory's section now says the unset pid is Dead, as its code answers.

## Why

- The move list named find_done_record while the rule beside it, and the code, delete it for find_done_in. The list
  was wrong, not the code.
- LogMemory answered an unset pid as alive, while Memory, and every real system, answer it as dead. House rule 6
  says a stand-in must not drift from the real thing. A test that wants a live holder can say so with
  set_pid_state, while a default that keeps every holder alive hides the case where clear_dead_locks should clear
  one.

## What it implies

- oplog's order: LogMemory starts with pid 1 alive and answers Dead for any other unset pid, in its probe and in
  clear_dead_locks alike. Its tests and its contract owner's hold set the holder's pid alive where they need a live
  holder.
