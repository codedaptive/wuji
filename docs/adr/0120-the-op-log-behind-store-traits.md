# 0120: the op log behind store traits (wave 2)

- Date: 2026-12-22
- Decided by: Designer-Wuji, while Bob was away (RD-away), from the house-rule plan Bob set (ADR 0107, wave 2), on
  Orc #17816.
- Spec changed: SPEC-api (the store traits, OplogStore, oplog-files, oplog-memory, the store suites, wave 2's done
  line), SPEC-layers (two new crates' kinds; the allowlist's oplog lines), SPEC-oplog ("Wave 2").

## Why
- **The case.** oplog is logic, yet it writes the log and the lock files, asks the system about processes, reads
  the clock and the random source, and runs git through gitio. So every oplog test is a real-disk test, and the
  house rule's third point (logic depends on interfaces only) is broken. Wave 2 of the plan splits it.
- **The cut.** Six small traits in wuji-api, cut by what oplog asks: the log file, the lock files, the pid probe,
  this process, the clock and the random source. They travel as one `OplogStore` value. The real ones are
  `oplog-files`; the stand-in is `oplog-memory`; one contract suite per trait runs on both. oplog's git calls go
  through wave 1's git traits, so oplog drops gitio.
- **The traits are low.** A log file that appends and reads back, and lock files that publish exclusively, rather
  than an "op log" trait with apply and recover. The logic (the queue, takeovers, recovery, undo) then stays in
  oplog and is tested once, on the stand-ins. A higher trait would have put that logic in both implementations.
- **Path forms kept, with one allowlist line.** folders, snapshot, join, land and cli call oplog with `common` and
  move onto the store in their own waves (3 to 5), as the plan orders. Until then each oplog function that takes
  `common` stays as a one-line call of its store twin over `oplog-files`. That needs the dependency `oplog ->
  oplog-files`, which the table forbids; it replaces `oplog -> gitio` on the allowlist and goes with the path forms.
  Wave 1 kept gitio's inherent methods for the same reason.
- **The callers' trait waits.** The trait the crates above call oplog through comes in wave 3 with its first users,
  as GitFolder's stand-in does.
- **Not chosen.**
  - Moving every caller onto the store in wave 2. It pulls waves 3 to 5's crates into this one, against the plan's
    order, and the callers would need `oplog-files` themselves, which is a worse breach.
  - Putting the path forms in oplog-files. An implementation that calls logic is a breach too, and it inverts the
    layers.
