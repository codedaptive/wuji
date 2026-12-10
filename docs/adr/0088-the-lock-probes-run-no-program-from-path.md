# 0088: the lock probes run no program from PATH

- Date: 2026-12-10
- Decided by: Designer-Wuji, 2026-12-10, from a low security finding in the claims check of the 0.9.4 documents and
  the orchestrator's recommendation. Bob is away; the change keeps every answer the probes give and only removes the
  PATH lookup.
- Spec changed: SPEC-oplog WO-oplog-3 (the host, and whether a pid is alive, with their tests); SPEC-platforms item 6.

## Why
- **What was found.** To record and check who holds a lock, oplog ran `hostname` and, on Unix, `kill -0 <pid>`, on
  Windows `tasklist`, each by bare name, so whatever program came first on PATH under that name ran with the user's
  rights inside every verb that takes a lock. git, by contrast, is run only from an absolute PATH entry (SPEC-gitio),
  and SECURITY.md counts a command the config did not name as a vulnerability. The risk is low, since a process
  that can put a program first on your PATH already runs as you, but the probes need no program at all.
- **Unix asks the system.** `kill(pid, 0)` and `gethostname` are the calls `kill -0` and `hostname` make. Asked
  through libc, which the program already links (ccvcslib and getrandom use it, and folders on Linux), they give the
  same answers with no process started: ESRCH is dead and everything else alive, as `kill -0`'s "no such process"
  was, and the host name is the one `hostname` printed, so locks written by earlier versions still name this host
  and a dead holder is still taken over. A pid of 0 or one too large for a `pid_t` is alive without a call, since
  `kill` would read it as a process group.
- **Windows runs its own tools by absolute path.** `tasklist.exe` and `hostname.exe` live in
  `%SystemRoot%\System32`; run by that path they are the system's, whatever PATH holds. Their output is read as
  before. Asking Windows through windows-sys instead would widen that crate's features, and a name from a different
  call might not match the one `hostname.exe` wrote into older locks.
- **Doubt still means alive.** Every way a probe can fail, `SystemRoot` missing included, answers alive or
  HostUnknown as before, so a lock is never taken over on doubt.
- **SECURITY.md** says today that Wuji finds `hostname` and `kill` on the path; that line changes in the release that
  ships this.
