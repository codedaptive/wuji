# 0110: a zombie lock holder is read through sysctl when proc_pidinfo is refused

- Date: 2026-12-17
- Decided by: Coord-oplog's pick (#15551), for Orc's amendment to WO-oplog-wz (#15543). The wording is
  Designer-Wuji's, while Bob is away.
- Spec changed: SPEC-oplog WO-oplog-3, the probe of a lock holder's process.

## Why
- **The case.** ADR 0105 made an unreaped zombie holder dead, read through `proc_pidinfo` on macOS. When macOS
  refuses `proc_pidinfo`, the probe fell back to `kill(pid, 0)`, which answers a zombie as alive. So the lock stayed
  held by a dead process.
- **The fix.** `sysctl` `KERN_PROC_PID` gives the same state and start through another door, so a zombie is still
  read as dead.
- **Doubt still keeps the lock.** `kill` is asked only when neither answers, and only ESRCH counts as dead. On
  Linux there is no second source, so with `/proc` unreadable the lock stays held, as before.
