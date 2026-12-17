# 0105: fair locks with a sure takeover, folder restart, and partner merges with table unions

- Date: 2026-12-17
- Decided by: creator, building ccwuji while Code Chi was stopped (Bob's stop of 2026-12-12; branch wz4, creator
  #15402); Designer-Wuji took the lines into the spec as built (Orc #15419). The lanes land the code with W-protect
  as release 1.3.0.
- Spec changed: SPEC-cli 01 (`join_wait_seconds`; `merge.union_tables` and `config.toml`; the wait for
  `join-<zone>`), 05 (`ccwuji folder restart`; "Cutting a request with partners", with `<zone>@<commit>`; harness
  verbs), 06 (after-publish takes one join lock at a time and waits per zone), 08 (restart in the help table and
  notes); SPEC-gitio (configured TOML unions in merge_tree); SPEC-join (partner merges settle receipts to the
  requesting zone; the cut reads a named request's branch); SPEC-oplog WO-oplog-3 (the start line, host names
  compared in one form, fair queues for `join-<zone>` and `folders`, zombie and reused-pid takeover, the 600 s join
  wait); SPEC-platforms 6 (procfs on Linux).

## Why
- **A dead holder kept a lock.** MOOT's `folders.lock` was held 17 minutes by a dead pid (moot #72100). An unreaped
  zombie answers `kill(pid, 0)` as alive, and a pid the system has given to a new process looks like its old
  holder. So the lock record carries the holder's start time, a zombie counts as dead, and a start that differs
  counts as dead. When either start is unknown, only death counts, so a lock is still never taken over on doubt.
  Host names written in two forms (case, a final dot, `.local`) were read as two hosts.
- **Waiters took turns by luck.** A busy zone's join lock refused at once, and many waiters on `folders` raced.
  Each `join-<zone>` and `folders` lock now has a first-in, first-out queue of tickets, and a join waits up to
  `join_wait_seconds` (600 by default) before it refuses. after-publish held every zone's join lock at once and
  left out any zone that was busy; it now waits its turn for each zone and holds one join lock at a time.
- **A zone could not start again.** A zone whose unpublished commits were abandoned had no way back to the origin
  branch without merging them. `folder restart` moves the zone to a commit on the origin branch, keeps the old tip
  under `refs/wuji/dropped/zone/<zone>/<op id>`, and refuses while any request is open or any work is unsaved, so
  no work is lost and `restore` can take it back.
- **Partner merges settled receipts to the wrong side, and tables conflicted needlessly.** A receipt settled to
  "the merge so far", so a partner's receipt could replace the requesting zone's. The requesting zone's tip now
  supplies every conflicted receipt. Files such as `jin.toml`, where both sides add entries to one TOML array of
  tables, conflicted on every pair of additions; `merge.union_tables` unions such tables by their `id`, and
  keeps a real conflict (two different edits to one id) as a conflict. `<zone>@<commit>` pins a partner at a
  commit, and a named request's branch is read as it stands, even after its zone has moved past it.
