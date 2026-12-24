# 0132: land behind join's and snapshot's traits (wave 4)

- Date: 2026-12-23
- Decided by: Designer-Wuji, while Bob was away (RD-away), from the house-rule plan Bob set (ADR 0107, wave 4), at
  the orchestrator's request once wave 3 was published. On Bob's review list.
- Spec changed:
  - SPEC-api: wuji-types' wave 4 moves; JoinOps and SnapshotOps in wuji-api; LogOps' and FileSystem's wave 4
    methods; join's Join and snapshot's Snapshot; the new crates join-memory and snapshot-memory; LogMemory's and
    system-memory's wave 4 behaviour; the join_ops and snapshot_ops suites and the new log_ops and file_system
    cases; wave 4's done line.
  - SPEC-layers: the two new crates' kinds; what the program builds for land; wave 4's allowlist lines.
  - SPEC-land: a new "Wave 4" section in the index. SPEC-join, SPEC-snapshot and SPEC-oplog: a "Wave 4" section
    in each.

## Why
- **The case.** land is logic, yet it calls join's and snapshot's functions, oplog's path forms and gitio's `Git`
  directly, and writes its guard's files and state files with std. So it holds four allowlist lines, and every land
  test builds the whole stack under it. House rule 3 is broken four times. Wave 4 of the plan moves land.
- **The traits hold only what land calls.** land calls eight join functions and one snapshot function. JoinOps and
  SnapshotOps are those, without `git` and `fs`, bound to one repository as LogOps is. A trait cut wider would carry
  methods with no caller. cli keeps its direct calls until wave 5, as the program may.
- **Two one-line compositions take no trait method.** run_in_group is the Runner's answer passed to a pure
  decision, and read_wuji_trailers is GitObjects' trailers passed to pick_wuji_trailers. ADR 0122 already settled the
  second one: a caller makes the git call itself and calls the pure part in wuji-types. The first follows that
  rule, so decide_group_run_end moves to wuji-types and land's bisect calls the Runner itself.
- **LogOps grows by what land needs.** land's remote intents, the marked log, its plain lock and the host name
  were never wave 3's. Their pure decisions (remote_intent_verdict, close_intent_record, the open-intent walks)
  move to wuji-types, so LogMemory decides them as oplog does (house rule 1).
- **The guarded origin is a second repository.** land reached it by its path, building a Git and a store of its
  own there. Now the program builds that repository's git and Log, with the kill probe in its store, and land is
  given them, as it is given its own.
- **The disk through FileSystem, with two methods more.** land's guard writes hooks that must be executable from
  the moment they appear, and judges whether git would run a chain hook. FileSystem has neither, so it gains
  write_whole_executable and runnable. Each holds platform code with no decision in it, as wave 3's methods do.
  The stand-ins keep an executable mark, so a land test sees the guard's work without a real disk.
- **Stand-ins answer what the suite pins and what the test sets.** That is how wave 3's runner stand-in answers
  (system-memory's runner runs nothing and answers what the test set), and how git-memory answers merges only for
  the shapes its suite pins. JoinMemory and SnapshotMemory answer the shapes every implementation must share
  (a missing onto or tip, an empty range, a Clean settle, the marker rule, a named path outside the folder) by the
  same checks and pure functions join and snapshot use. Everything else comes from the answers the land test sets,
  and an unset call fails the test. So a land test chooses join's answer the way a join test chooses git's, and
  join's replay is proven once, by join's own tests and the join_ops suite. SPEC-layers says a case the stand-in
  cannot honour is not a case of the suite, so the real behaviour beyond those shapes stays join's and snapshot's
  own tests.
- **No path forms.** As in wave 3, every caller of land changes in the set, and the program builds the real ones.
  land's four lines go, and only `oplog -> oplog-files` is left for wave 5.

## Not chosen
- **JoinMemory as join over git-memory**, replaying for real. land's tests would then reach through join's logic,
  two levels deep, against house rules 5 and 8 and SPEC-layers' "logic tests use stand-ins". ADR 0122 refused the
  same for LogOps.
- **A JoinMemory that replays in a simpler way of its own.** Its replay would be a second copy of join's mapping,
  which house rule 1 forbids. It would also drift from join's unless every case were in the suite, and those
  cases need real merges that a stand-in cannot hold.
- **SnapshotOps and JoinOps methods for every public function.** Without a caller they would be cut again from
  what wave 5's verbs call.
- **A run_in_group method on SnapshotOps.** It would hold one line, and the Runner is already an interface land may
  take.
