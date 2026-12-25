# SPEC oplog

The operation log, undo and restore, locks, change IDs and repeat-safe operation keys: nothing lost, nothing twice.
This spec says what each does. Where each part lives, from wave 2 on, is in "Wave 2" below and in SPEC-api.

## Wave 2: the logic over the store's traits (ADR 0120)
- **What oplog is.** The logic: apply and its protected and with-step forms, recover, close_intent, history,
  undo and restore, the locks' queue, takeovers and staleness, change IDs and trailers, and the rename's refs step,
  with every pure decision and the record and lock-file text. It depends on wuji-types and wuji-api only: its
  dependency on oplog-files went with the path forms ("Wave 5"). Everything that touches the disk, a process, the clock or the
  random source is oplog-files' (SPEC-api).
- **Git through the traits.** Each function that takes `git` takes `&G`, `G: ?Sized` bound by the traits it calls:
  GitRefs (read_ref, list_refs, check_ref_format, update_refs_labelled), GitHistory (merge_base, for a protected
  ref's fast-forward) and GitObjects (trailers, with_trailers). A caller that passes a `gitio::Git` changes nothing.
- **The store forms.** Each public function that takes `common: &Path` has a twin named `<name>_in` that takes
  `store: OplogStore` in its place, its other arguments and its answers the same. A function that also takes a
  `pids: &dyn PidProbe` takes it from the store in its twin. So do those that read the system with no `common`:
  `new_op_id_in(store)` (clock and pid), `new_change_id_in(store)` (entropy), `release_lock_in(store, lock)`.
  - with_lock_notifying's twin is `with_lock_notifying_in(store, name, key, wait, notify, work)`.
  - The log's own lock is taken with the store's probe, never one of its own.
  - A wait sleeps and measures through the store's clock, so a test on the stand-in waits no real time.
  - The refs step's twin, `move_old_refs_in(git, store, actor, old_folder_left: Option<PathBuf>)`, is refused as
    FolderNotMoved when given a folder; oplog-files' old_folder_left gives it. From wave 5 the twin takes it from
    the store's `old_folder_left` (SPEC-api OplogStore, ADR 0147) and drops the argument.
- **The path forms, until Wave 5 removed them** ("Wave 5", "What goes"). This records what they were. Each function that takes `common` keeps its name, arguments and answers, and is one line: its
  twin over `oplog_files::Files::at(common).store()`, with the caller's probe in the store when it takes one. They
  serve the crates whose waves have not come; oplog's own code calls only the twins. Each goes when its last caller
  outside oplog has moved (SPEC-layers), wave 5 at the latest.
  - `new_op_id()`, `new_change_id()` and `release_lock(lock)` keep their no-argument or lock-only forms the same
    way: each is one line over oplog-files' real store. release_lock's is `Files::of_lock(&lock.path)`, the
    store whose locks folder is the lock file's own folder, so oplog counts no folder depth and AcquiredLock is
    unchanged.
  - The path forms carry no CONDITIONS lines of their own: each is its twin over the real store, and the
    program's end-to-end tests reach them through the verbs.
  - `lock_path(common, name)` is a path form over `lock_path_in(store, name)`, which is the store's
    `locks.path` of the lock's file name (BadName as before).
- **Re-exports until their callers moved; Wave 5 removed them.** oplog re-exported, under the names its callers used, oplog-files'
  `KillPidProbe`, `host_name`, `unix_now`, `oplog_path`, `move_store_folder` and `FolderMoved`, wuji-api's
  `PidProbe`, and the data moved to wuji-types (SPEC-api). `oplog_path(common)` is the log's place on disk, so it
  lives with LogFile in oplog-files. oplog takes `OperationLabel` from wuji-types, where it has been since wave 1;
  `op_label` stayed in oplog until wave 4 moved it (below). Wave 5 removed every one of these re-exports with the
  path forms ("Wave 5"): the probe types are `wuji_types::PidState`, `wuji_api::PidProbe` and
  `oplog_files::KillPidProbe`, and no `oplog::` name is left for them.
- **Tests.** oplog's own tests, zut and zit, reach the store only through oplog-memory and git only through
  git-memory. A test this spec names that needs real files, processes, the clock or the random source (the
  spellings of one lock, the probes and zombies, the host name, durability, the rename's folder layouts) is
  oplog-files' own test, in the oplog zone. Every other one (recover's decisions, undo and restore, the evidence
  refusals, the queue's order, takeovers, guards) runs on the stand-ins. The RITs stay Nagatha's.
  - **What the stand-ins cannot hold** (Coord-oplog #18163) goes here:
    - A refused ref name: oplog's refusal (BadMove) is tested on a name git-memory refuses. Which names real git
      refuses is gitio's: a refs contract case where git-memory gives the same answer, else gitio's own test.
    - A writer killed at the update-ref boundary, then recovered: Nagatha's RIT (Tests, below).
    - Waiting on an `oplog` lock that another process's apply really holds: the program's end-to-end test, or a
      RIT.

## Wave 4: the op log for land (ADR 0132)
- **LogOps grows by what land calls** (SPEC-api): with_lock, open_remote_intent, close_intent, read_marked_log and
  host_name, each on oplog's `Log` one call of its twin (`host_name` the store's ThisProcess). LogMemory answers
  them as SPEC-api says.
- **What moves to wuji-types.** RemoteIntentOutcome, IntentClose, MarkedRecord and MarkedLog, and the pure
  open_intents, open_marked_intents, op_label (with WUJI_OP_ENV), remote_intent_verdict and close_intent_record with
  the record walks they use. oplog's twins call them from there. oplog re-exported them under their old names
  until the set after wave 4 removed every re-export (SPEC-api "The re-export", ADR 0141).
- **What stays.** The path forms of the functions land called (open_remote_intent, close_intent, read_marked_log,
  with_lock, recover) stay while cli calls them; each goes with its last caller outside oplog (wave 5 at the
  latest). read_wuji_trailers stayed for cli. Wave 5 removed all of them, read_wuji_trailers included ("What goes").

## Wave 5: the op log for verbs (ADR 0142)
- **LogOps grows by what verbs calls** (SPEC-api "Wave 5", its LogOps table): undo, restore,
  check_restore_ref_names, read_ref_value, move_old_refs, lock_path and clear_dead_locks, each a method on `Log`,
  one call of its twin over the Log's store. check_restore_ref_names and read_ref_value have no twin: each is one
  call of the function over the Log's git. LogMemory answers each new method from the state it holds, as it
  answers wave 3's (SPEC-api oplog-memory, ADR 0147).
- **What moves to wuji-types** (SPEC-api, wuji-types "wave 5"): the pure encode_marked_record with the whole
  record format (OpRecord's JSON encode and decode, valued and marked forms), history_matches with HistoryFilter,
  find_undo_target, plan_restore and recovery_close_valued, and OpCaller and JOIN_WAIT_DEFAULT. find_done_record does
  not move: it did what wave 4's find_done_in does, so oplog deletes it and its callers call find_done_in. With them go the pure steps of undo_in and
  restore_in that LogMemory needs to answer alike (plan_undo, value_as_of_op, value_after_move, zero_oid_like,
  refuse_evidence_moves with EVIDENCE_PREFIX, name_moves and caller_op; ADR 0147). oplog deletes its copies and
  their sibling tests, and calls them from wuji-types. A pure helper cli already takes from oplog's
  re-exports (the JSON writers, zone_is_valid, decide_recovery) is called from wuji-types, where it lives. None is
  a method.
- **oplog-files' functions that cli calls.** cli calls move_store_folder and the system's unix_now through oplog's
  re-exports, and verbs cannot depend on oplog-files. The time comes through LogOps' unix_now. The store folder's
  move is a step the program runs before it builds the Log (SPEC-api "Wave 5"), and verbs then runs move_old_refs,
  so the rename keeps its order: folders, then refs ("The rename's move").
- **What goes.**
  - Every path form: each function that takes `common`, `lock_path`, and the no-argument and lock-only forms of
    new_op_id, new_change_id and release_lock. With them go the forms Wave 4 kept for cli, and read_wuji_trailers,
    whose callers take GitObjects' `trailers` and wuji-types' pick_wuji_trailers (ADR 0122).
  - The twins keep their `_in` names, so no other caller changes.
  - oplog's dependency on oplog-files goes, and with it the allowlist's last line, `oplog -> oplog-files`
    (SPEC-layers). oplog then depends on wuji-types and wuji-api only.
  - Every re-export that "Wave 2" lists, and the `Files` re-export, go if the re-export set (ADR 0141) has not
    already removed them.
- **Who builds the store.** The program: `oplog_files::Files::at(common).store()`, and `Files::of_lock` where it
  releases a lock by its file. The program also builds the store's probe for a guarded origin (SPEC-land "Wave 4"),
  and only the program knows the store's layout.
- **Tests.** oplog's tests reach the store only through oplog-memory and git only through git-memory.
  tests/oplog/clear_dead_locks.rs, which ran a path form on real files, goes: its lock decisions are the
  clear_dead_locks_in rows, and its missing-locks-folder case is oplog-files' own (tests/lock_files.rs::list).
  read_wuji_trailers' cases go with it, since wuji-types' pick_wuji_trailers proves them; old_trailers.rs keeps
  write_wuji_trailers. The CONDITIONS sections of read_wuji_trailers and clear_dead_locks go with their functions.

## WO-oplog-1: the log and the atomic ref move
- Store: `<git-common-dir>/wuji/oplog.jsonl`, one JSON line per record, appended with O_APPEND and fsync.
  Each append syncs the file, then its folder `<git-common-dir>/wuji/`, so a log file the append created survives
  a crash. On Windows only the file is synced: std's open of a folder is refused there (Access denied), and NTFS
  journals a folder's entries itself (SPEC-platforms, ADR 0025).
- Record: `{op_id, key, kind, actor, reason, at, phase, moves:[{ref, old, new}], values?, result?}`; phase is
  `intent` | `done` | `failed`. `actor` comes from the caller (who asked), `reason` a sentence.
- `values` (WO-oplog-12): name/value pairs, `&[(String, String)]`, that the caller passes as their own
  argument to apply_with_values, apply_protected_with_values and apply_protected_with_step (Op itself carries
  none). They are written in the intent record, kept in the done record and read back with the record
  (ValuedOutcome's `values`). The JSON key is omitted
  when empty, so older logs stay byte-identical and older records read as empty. oplog gives the names no meaning.
- `apply_protected_with_values`: apply_protected's refusal of a protected ref's
  move that is not a fast-forward (Protected, nothing written), with values recorded as apply_with_values records
  them. join's join-zone-request op uses it (SPEC-join WO-join-7).
- `apply_protected_with_step(git, common, op, protected, values, step) -> ValuedOutcome` (ADR 0046):
  apply_protected_with_values, with the caller's `step` run after the intent is appended and before the
  transaction, so a teardown that touches the disk is in the log before it starts. `values` are written in the
  intent, the done record and a failed step-refused record (SPEC-folders WO-folders-8's teardown
  writes its evidence in the intent). A done record with the op's key, and without a remote mark (apply, step 1),
  answers Repeated with that record's values and runs no step (repeat-safe).
  - A step that fails closes the intent `failed` as `{outcome: step-refused, why}` (OpResult StepRefused, `why`
    the error's text), moves no ref, and returns the step's own error. The step is
    `FnOnce() -> Result<(), OplogError>`: the caller gives a git failure as Git, a file failure as Io, and any
    other refusal of its own as `OplogError::StepRefused { why }` (ADR 0065), whose text is `why` as given, so the
    record's why reads as the step's refusal and never as a malformed log. oplog never answers StepRefused itself,
    and it has no source. A new OplogError arm needs an arm wherever a match on OplogError is exhaustive: cli's
    undo report is (its catch-all went with the lock report's fix-forward), so cli adds StepRefused there as exit 5,
    `refused by its step: <why>`, though undo runs no step and never receives it; its restore report keeps a
    catch-all.
  - A StepRefused result is read only from the log, never from an apply's answer: apply hands the step's own error
    back and answers no Failed outcome for it, so an apply's Failed outcome is always a ref not at its expected
    value (SPEC-folders WO-folders-8 "A refused step"). `ccwuji log` is the one report that prints a step-refused
    record, as `step refused: <why>`, and it never says a ref moved: a step refusal moves nothing (SPEC-cli 05
    `ccwuji log`). The reports of an apply's answer (undo, save, restore, snapshot) need no words for it.
  - When the step fails and the failed record cannot be written either, the step's error is still the one
    returned, the write error is dropped, and the intent stays open for the next recover to close failed
    not-moved, which is true since no ref moved (as with_lock lets the work's error win over the release's).
  - recover treats its open intent as any other (all at old: failed not-moved), and the caller's repeat runs the
    step again, so a step must be safe to repeat. folders' remove and sweep use it (SPEC-folders WO-folders-8).
- `apply(op)`: (1) if a `done` record with this key exists, return its result and move nothing (repeat-safe). Only
  a record without a remote mark counts: a remote-marked done record is a move on a remote, never an earlier run of
  a local op (ADR 0145, WO-oplog-2 "A remote-marked record is not a step here");
  (2) append `intent` with every planned move; (3) one gitio `update_refs_labelled` transaction carrying the op
  label (`WUJI_OP=<op id>`), each move with its expected old; (4) append `done` or `failed` (failed names the
  ref not at its expected value and its actual value). It answers `ApplyOutcome`, each arm carrying the record that
  settles the op: `Done(record)`, the refs moved and the done record appended; `Repeated(record)`, the earlier
  done record of step 1, nothing moved or appended; `Failed(record)`, a ref not at its expected value, nothing
  moved, the failed record appended. Anything else (a refused ref name, a failure of the log or of git) is an
  OplogError.
- `recover()`, run at the start of every command: for each `intent` with no closing record, read the refs: all at
  `new` -> append `done`; no ref whose move changes something at `new` -> append `failed` as
  `{outcome: not-moved, refs: [{ref, actual}]}` (the transaction is all-or-nothing, so nothing moved; the caller's
  repeat redoes it once). A no-op move (old == new, or deleting an absent ref) proves nothing and is not counted.
  Some changing moves at `new` and some not means a foreign move: refuse
  and report it. recover settles every intent before it answers, so a refusal never stops the intents after it.
  From wave 5 (ADR 0149) a recover that refuses answers `RecoverStopped { closed, error }`: the records it appended
  for the intents it did close, in log order, and the first error, so a caller can report what closed beside the
  refusal (SPEC-cli 01 "The MOOT-aware mode", `recovery`). recover_kind, which shares the fold, answers the same
  way. land's callers, which report only the error, take `error`. So does the rename (move_old_refs_in, and
  oplog-memory's move_old_refs): its recover_kind settles only rename intents, its callers act on the error
  alone, and RenameError carries the error with no slot for `closed`. Before the intent, apply refuses a ref name that
  fails `check-ref-format` or is not under `refs/` (`heads/main` passes the check, and update-ref would write it
  to `.git/heads/main`, where read_ref cannot see it); refs are read by full name.
- Remote intents (WO-oplog-13): a separate entry point opens an intent for a move on a remote
  (op, remote name): the intent record is marked with the remote and written with no local transaction. Op,
  RefMove and apply are unchanged. recover leaves a remote intent open: not read, not closed, not foreign.
  `close_intent(op_id, Done | Failed{refs})` lets the caller who read the remote close it, once: Done as done
  (Moved), Failed as failed, `not-moved` naming each given ref with the value the caller read there (None:
  absent). Only the caller read the remote, so what a close means is the caller's to say: a push to a remote need
  not be all-or-nothing, so a failed close can follow moves of the op that did reach it, the refs it does not
  name (a backup's, SPEC-land 08). Unlike recover's failed record, it does not say that nothing moved.
- Each record is one write(). A torn line (JSON or UTF-8 cut short by a kill mid-write) is skipped wherever it
  is: the next append starts on a line of its own, so a torn tail can end up mid-file. recover lists each one. Any
  other unreadable line is refused by every reader that reads it. recover and history read the whole log, so a
  command never starts on a log holding one.
- **open_intent reads from the end** (ADR 0068). The guard hook runs inside every ref transaction and asks
  `open_intent(op_id)` for one op, so its cost must not grow with the log. It reads the log's lines from the last
  back and stops at the newest record of `op_id`: an intent is open and answers its moves, a done or failed record
  answers none, and no record of it, the whole log read, answers none. Torn lines are skipped wherever met; an
  unreadable line met before the stop is refused as Malformed with no line number (it is counted from the end);
  lines past the stop are not read, so a bad line there does not fail the hook (recover reads them at the start of
  every command). Op ids are unique, so the newest record of one is its last.
- The command layer holds `join-<zone>` or `land` (WO-oplog-3) around recover and apply. The rename's refs step
  holds `rename` and settles only its own kind's intents (below).
- **The log's own lock, `oplog`** (ADR 0055). Commands under different locks share one log, so recover under one
  lock could settle an intent another lock's apply has open, between its intent and its transaction, as not moved;
  the guard hook then finds no open intent and refuses the move. So every writer of the log holds the lock `oplog`
  (WO-oplog-3) from its first record to its last: apply (and the protected and with-step forms, step included) from
  the intent through the closing record; the remote intent's open and close_intent; the lock-takeover op; and
  recover for its whole pass. `oplog` is always taken last and held while no other lock is taken, so it never
  deadlocks with `join-<zone>`, `land`, `rename` or `folders`. Readers take no lock: history, open_intent and the
  guard hook, which runs inside apply's transaction while apply holds `oplog`, never run recover and never take
  it. A held `oplog` is waited for, as a short bounded retry (its bound the oplog lane's), and only past that bound
  refused as any held lock is; a dead holder is taken over as WO-oplog-3 says. recover takes it also on a store
  with no log yet, so it makes the store's locks folder, as taking any lock does (WO-oplog-3), and writes nothing
  else. Every verb runs the rename's folder step before recover ("The rename's move"), so this never makes
  `<git-common-dir>/wuji/` beside an old `mortar/`.
- Reading: `history(filter by ref | key | actor)`.
- Lock takeovers: WO-oplog-3's acquire returns the previous holder; this order writes the takeover as an op
  (kind `lock-takeover`, actor = the new holder, reason naming the old pid, host and key).

## WO-oplog-2: undo and restore
- `undo(scope)`: the last `done` op touching the scope's refs, reversed as a new op (expected = its `new`). Refused
  when a ref moved since, naming the op and actor that moved it.
- `restore(op_id, refs)`: every named ref to its value as of that op, as one new op.
- **A remote-marked record is not a step here** (ADR 0136). A remote intent and its close (WO-oplog-1, "Remote
  intents") record moves on that remote, which can name a local ref's own name (save-push's, SPEC-land 08). No
  ref in this repository moved. So undo never takes one as its op, a ref "moved since" never counts one, and
  restore reads a ref's value as of an op from the records without the mark. Every reader that finds a step by
  the refs it moved reads the mark to pass over them (read_marked_log). The record itself is unchanged. apply's
  repeat check by key passes over them too (WO-oplog-1, step 1; ADR 0145), so an undo or restore whose key a done
  remote record also carries moves its refs and is not answered Repeated. A remote intent's own repeat check is
  remote_intent_verdict's, unchanged.
  ZIT (oplog): a done op moving a ref, then a remote intent naming the same ref closed Done; undo takes back the
  op and is not refused as moved since, and restore to the op reads the local value. And: a remote intent with key
  K closed Done, then an apply with key K moves its refs and answers Done, not Repeated.
- Protected refs (caller supplies the list: the origin branch and each protected branch guard.json lists, SPEC-cli
  01 and SPEC-land 06; proven commits) are never moved backward; refused.
- Evidence records (`refs/wuji/evidence/...`, SPEC-land 10) are written once and never moved, so undo and restore
  never move one (ADR 0038). An op whose undo, or a restore whose refs, would create, move or delete such a ref is
  refused before anything moves, naming the ref: `<ref> is an evidence record, which is never moved` (cli exit 3).
  This holds whatever the op's kind, so an `evidence-record` or `evidence-fetched` op is never undone. A record is
  created only by those two ops (SPEC-land 10), never by undo or restore (ADR 0043).

## WO-oplog-3: locks
- `<git-common-dir>/wuji/locks/<name>.lock`, holding pid, host, op key and lock time. When available,
  a fifth line `start=<decimal>` records the process start (Unix microseconds on macOS, clock ticks since boot
  on Linux). Four-line records remain valid. Exclusive create: the record
  is written to a create_new temp file in the locks dir and published with link(2), which fails if the name exists;
  the lock is never seen empty.
- The host is this machine's name as the system gives it, with no program found on PATH (ADR 0088). On Unix it is
  `gethostname` through libc, no program run: the name `hostname` prints, so a lock an earlier ccwuji wrote by
  running `hostname` names the same host. On Windows it is what `%SystemRoot%\System32\hostname.exe` prints, run by
  that absolute path. The name is judged as before: one word with no whitespace or control character, else
  HostUnknown; so is a name the system does not give, a `SystemRoot` that is unset, empty or not absolute, and a
  `hostname.exe` that cannot run or fails.
  Compare both host names ignoring ASCII case, a final DNS root dot and a single label's `.local` suffix.
  Keep other DNS domains distinct and preserve the spelling on disk.
- Names: `join-<zone>` (one per zone), `land` (one), `rename` (one; the rename's move, below), `folders` (one per
  store: the store steps of folders run one at a time, SPEC-folders §WO-folders-1), `folder-<id>` (one per folder:
  its checkout, SPEC-folders "Two locks", ADR 0109; waited for and queued as `folders` is) and `oplog` (one; the log's writers,
  WO-oplog-1, ADR 0055). A refusal names the holder and since when. `land` and `rename` refuse at once.
- **How long a take waits** is wuji-types' `lock_wait_bound(&LockName, wait: Duration) -> Option<Duration>`
  (SPEC-api; ADR 0123), the one home of these bounds:
  - `oplog`: 10 seconds, whatever `wait` the caller gave;
  - a queued name (`join-<zone>`, `folders`, `folder-<id>`): the caller's `wait`;
  - `land` and `rename`: None, refused at once.

  oplog's decide_lock_wait takes the bound from it and keeps only the retry decision: a held lock, a takeover in
  progress or a contended create is retried while the time waited is below the bound, and refused once it is not.
  So a bound of zero refuses at the first attempt, and the notifier is never called.
- **What a name may hold** (ADR 0109).
  - A zone is 1 to 100 ASCII letters, digits, `-`, `_` or `.`, not starting with `.`.
    `wuji_types::zone_is_valid(zone: &str) -> bool` answers this rule (WO-oplog-zone-name-pub). cli's `zone
    set --add` calls it (SPEC-cli 05, ADR 0115) and holds no copy of the rule.
  - A folder id is 1 to 100 ASCII bytes, not `.` or `..`, with no `/`, `\` or control character.
    `wuji_types::folder_id_is_valid(id: &str) -> bool` answers this rule. folders calls it and holds no copy of the rule.
  - `wuji_types::MAX_NAME_BYTES: usize = 100` is the one home of both names' 100. folders' check_name decides an
    over-long name by folder_id_is_valid and reads the number for its refusal text, `is over <MAX_NAME_BYTES>
    bytes`, from this constant.
  - **A branch's join lock** (ADR 0174). A checkout's `join-<parent>` and push's `join-<branch>` (SPEC-checkouts)
    name a branch, and a valid branch name may hold `/` or bytes the zone rule refuses. Their key is
    `wuji_types::branch_lock_key(name: &str) -> String`, `name` the branch without `refs/heads/`: each byte outside
    ASCII letters, digits, `-`, `_` and `.` becomes `_`, and the result is cut to MAX_NAME_BYTES bytes. A branch
    name never starts with `.`, so the key meets the zone rule, and a name that already meets it is its own key
    (`main` gives `join-main`). Two branches may share a key (`a/b` and `a_b`). That only makes their joins wait
    for each other, and one branch never gets two keys, so no move of a branch goes unguarded. On a volume that
    ignores case, case variants of one branch share one lock file, as they share one ref. Every caller names a
    branch's join lock through this function and holds no copy of it.
  - So the longest file a lock makes, its takeover guard, reap guard, wait tickets and temp files included, stays
    under the 255 bytes a file name may hold.
  - A name outside its rule is refused as BadName before any file is made. The refusal states both rules:
    `bad lock name "<name>": a zone is 1 to 100 ASCII letters, digits, '-', '_' or '.', not starting with '.'; a
    folder id is 1 to 100 ASCII bytes, not '.' or '..', with no '/', '\' or control character`.
  - ZUT: the lock's file name for good ids, a 100-byte one included, and BadName for each refused shape: empty, 101
    bytes, `.`, `..`, `/`, `\`, a control character, a non-ASCII byte.
  - ZIT (oplog zone): a lock on a 100-byte folder id is taken over from a dead holder, its takeover guard and temp
    names at full length, and released, in a throwaway store.
- Each `join-<zone>`, `folders` and `folder-<id>` lock has its own FIFO queue. A taker publishes one lock record beside
  the lock as `<name>.lock.wait-<number>-<nonce>`, one number above the largest waiting ticket.
  A random nonce orders concurrent registrations with equal numbers and prevents reuse of a dead ticket's
  file name. Only the first waiter attempts exclusive create or takeover. Even a zero-bound caller respects
  the queue. Acquisition, timeout and errors retire the ticket. Waiters skip cancelled tickets and remove
  stale tickets under the same process rules as stale holders. A dead holder is taken over immediately.
- **clear_dead_locks** (for uninit, SPEC-cli 09 step 4): `oplog::clear_dead_locks_in(store: OplogStore, held:
  &[LockName]) -> Result<Vec<String>, LockError>`, its probe the store's (LogOps' clear_dead_locks, "Wave 5"). It
  judges every lock file in the store's locks folder (`<common>/wuji/locks/`)
  whose name is not one of `held`'s file names (lock_file_name), as a taker judges a holder: by its record and the
  same process rules. A dead holder's lock is removed with its takeover and reap guards and its wait tickets, as a
  takeover would remove them, and a stale ticket is removed as a waiter removes it. A live holder, or a ticket
  whose process is live, is LockError::Held naming the lock and that record, with nothing removed by this call.
  A record it cannot read is judged as a taker judges one. Two things differ from a take, since uninit deletes the
  state next and no later taker comes:
  - A reap guard (WO-oplog-5) is judged by its own record, as a holder is: a dead maker's is removed with its lock,
    a live one is LockError::Held. A take still refuses on a crash-left reap guard, as WO-oplog-5 says.
  - It writes no op record for what it removes, and takes no `oplog` lock: the log is deleted after it. What it
    removed is its Ok.

  Ok holds the file names it removed, sorted; no locks folder is Ok and empty. It is the one place that judges a lock by its file alone, so no caller re-implements
  oplog's names or guards.
- `with_lock` waits up to 600 seconds per join lock (`wuji_types::JOIN_WAIT_DEFAULT: Duration`, the one home of that
  600) and 120 seconds for `folders` and for each `folder-<id>`.
  `with_lock_waiting` takes the caller's bound, `wait`, for the one lock it names, whichever kind: a
  `join-<zone>`, `folders` or a `folder-<id>` alike (ZUT: a held folder lock is retried under the bound and refused
  at it). `with_lock_notifying_in(store, name, key, wait, notify, work) -> Result<T, HeldLockError<E>>` is
  with_lock_waiting that also calls `notify(&LockRecord)` once when it starts to wait for a known holder. It takes
  no `git`, since the take reads none, and its probe is the store's. The path form's one-value argument,
  `oplog::LockRequest` (ADR 0119), went with the path forms ("Wave 5"). The CLI reads `join_wait_seconds` from the repository config and `WUJI_FOLDERS_WAIT_SECS` from
  the environment (whole seconds, default 120 if absent or invalid). Zero gives one attempt.
  A verb waiting on `folders` while holding `join-<zone>` keeps its join lock until its work finishes.
- **One lock, one file, whatever the spelling** (ADR 0046). A lock
  is keyed on its file's real identity, never on a path's text. Each lock is one file in the store's own locks
  folder, and the exclusive create (link(2)) is decided by the file system on that folder. So every spelling of
  the store's path (through a symlink, `/tmp` against `/private/tmp`, a `..` part, a case variant on a volume that
  ignores case) names the same lock, and two spellings of one lock cannot both be held. A lock name has no second
  spelling of its own: names are ASCII (`land`, `rename`, `folders`, `join-<zone>` with the zone's letters,
  digits, `-`, `_` and `.`, and `folder-<id>` with the id's ASCII bytes), so no Unicode folding applies; on a volume that ignores case, `join-Cli` and `join-cli`
  are one file and one lock, as git's `zone/Cli` and `zone/cli` are one ref there. Nothing decides who holds a lock
  by comparing lock paths as text.
  - ZIT (oplog zone): a lock held through one spelling of the store refuses acquire through another, naming the
    holder: a `..` part (every platform), a symlinked folder (Unix), and a case variant where the volume ignores
    case (probed first; skipped where the volume keeps case).
- Take over only on the same host when the pid is gone, the holder is a zombie, or the observed process
  start differs from the recorded start. If either start is unknown, only death establishes staleness.
  The same rule applies to takeover guards. Acquire returns the previous holder and WO-oplog-1 logs it.
  The rule is one pure function, wuji-types' `decide_lock_staleness(holder, this_host, state) -> LockStaleness
  { Stale, Held }` (SPEC-api, the lock rules; ADR 0152). oplog's lock taking, its takeover and oplog-memory's
  clear_dead_locks all judge a holder by it, and none keeps a copy.
- Ask the system directly, leaving a lock held on doubt (ADR 0088). Read state and start together:
  - on macOS through `proc_pidinfo(PROC_PIDTBSDINFO)`, and when that is refused, through `sysctl` `KERN_PROC_PID`
    (`kp_proc.p_stat`, where `SZOMB` is a zombie, and `p_starttime` is the start; ADR 0110);
  - on Linux through `/proc/<pid>/stat` (state `Z`, start in field 22).

  A zombie (exited, not yet reaped) is dead. When none of these answers, `kill(pid, 0)` is asked through libc.
  Only ESRCH is dead. Any other failure, EPERM included, leaves the lock held. Linux with `/proc` unreadable falls
  back the same way.
  A pid of 0, or one too large for a `pid_t`, is alive without calling `kill`, since it would
  read it as a process group. Windows has no `kill`, so there it is `tasklist /FI "PID eq <pid>" /FO CSV /NH`, run
  as `%SystemRoot%\System32\tasklist.exe` by that absolute path: dead only when tasklist exits 0 and no row's PID
  field is that pid. The PID field is read, never tasklist's message, which Windows translates. A `SystemRoot` that
  is unset, empty or not absolute, a probe that cannot run, and one that fails each answer alive (SPEC-platforms,
  ADR 0024).
  - The answer is `wuji_types::PidState {Dead, Zombie, Alive(Option<u64>)}`, the u64 the process start when the
    system gave one (None on doubt). `wuji_api::PidProbe` is the interface: `pid_alive(pid) -> bool` is true when the
    process can still run, or on doubt, so a zombie is not alive; `pid_state(pid) -> PidState` has a default from
    pid_alive (`Alive(None)` or `Dead`), and `oplog_files::KillPidProbe`, the probe that asks the system as above,
    answers it from state and start read together. A caller that must know a child was reaped waits for it
    (waitpid); `!pid_alive` only says it can no longer run.
  - ZIT (oplog zone): this process is alive and a child that has exited and been waited for is not; pid 0 is
    alive; the host name equals what `hostname` prints (Unix). On macOS and Linux a waiter wins `folders`
    within a second while the exited holder remains unreaped. Binary (cli): with a PATH that holds only git, a
    verb that takes a lock records this host in it and takes over a dead holder's lock on this host.
  - ZUT (ADR 0110): the decision over the answers. proc_pidinfo refused and sysctl answering SZOMB is dead. Both
    refused, with ESRCH, is dead. Both refused, with EPERM, is alive.
- Takeovers are serialized by a `<lock>.takeover` guard, made the same way (create_new temp + link(2)). A guard
  present refuses with TakeoverInProgress naming its holder only when that holder is live or on another host, or
  when a crash-left reap guard stands (WO-oplog-5); a dead holder's guard on this host is removed there.

## WO-oplog-5: stale takeover guard (after WO-oplog-1)
- A `.takeover` guard whose holder is a dead pid on this host is removed; a live or other-host holder still
  refuses as in WO-oplog-3.
- One taker removes a given dead guard: it first makes a reap guard `<lock>.takeover.reap-<pid>-<since>` (exclusive
  create), named for the dead guard's pid and time. A reap guard left by a crash refuses, as a takeover guard does.
- acquire returns every guard it removed in that call, in order, on success (AcquiredLock) and on each refusal
  (`removed_guards` on the LockError); the caller logs each removal as an op. A refused take of `oplog` itself
  cannot log them, since logging needs that lock: its refusal names each removed guard in its text, and nothing
  is written. When a take of another lock removed guards and is then refused because a live holder has it, and
  `oplog` cannot be taken to log the removals, that lock's refusal is the answer (exit 4, naming its live holder
  and since when), its text naming each removed guard; nothing is written. Those are the guards its own take
  removed, then any the refused take of `oplog` removed, each list in its order, so no removed guard goes unnamed.

## WO-oplog-4: change IDs and trailers
- Change ID: 128 random bits, written as 32 chars of `k`..`z` (jj's alphabet, cannot be mistaken for a hex hash).
  The bits come from the system's random source through the `getrandom` crate, the same call on every platform
  (ADR 0025). When the system gives none, the answer is Random, naming the cause.
- Trailers: `Wuji-Change-Id`, `Wuji-Request`, `Wuji-Zone` and `Wuji-Squash-Of`, written and read through gitio
  `trailers`.
- Same change ID kept across edits and replays: the replay copies trailers.
- A commit made before the rename carries `Mortar-Change-Id`, `Mortar-Request`, `Mortar-Zone` or `Mortar-Squash-Of`.
  Every reader takes each as the old spelling of its `Wuji-` trailer; a message carrying both spellings of one trailer
  is read by its `Wuji-` one. A trailer Wuji adds to a message is always a `Wuji-` one. A replay copies a message as
  it is (SPEC-join WO-join-1), so a commit replayed from one made before the rename keeps its `Mortar-` trailers, and
  the readers take them as above (ADR 0027).

## The rename's move (ADR 0027)
A repository Wuji used before the rename holds its state under the old names. The verbs move that state to the new
names in three steps, so it works under `ccwuji` with no step by hand.
- **When, and in what order.** Every verb that reads the store (all but help, `--version`, install, uninstall and
  guard-hook) runs the three steps before the verb, in this order: the folder, the hooks, the refs. Each step has its
  own trigger, looked at on every such verb whatever the others found, so a kill after any step leaves nothing
  stranded: the next verb finishes the rest. A step whose trigger finds nothing does nothing.
- **Hooks before refs.** Every ref transaction runs the store's `reference-transaction` hook. Until it is rewritten,
  Wuji's old hook runs `mortar`, which is no longer on PATH once the old binary is gone; it fails, and git aborts the
  transaction. So the hooks are rewritten before any ref moves.
- **1. The folder** (oplog). Trigger: `<git-common-dir>/mortar/` is there and `<git-common-dir>/wuji/` is not. It is
  renamed to `<git-common-dir>/wuji/` in one rename, which is atomic on one filesystem; the op log, locks, config,
  guard.json and every other file in it move with it. Of two runs that race, the one whose rename fails because the
  folder already moved goes on as if it had moved it. Both folders there: exit 3 naming both, nothing changed; next:
  keep the one in use and move the other out of the store by hand. Second trigger, looked at whatever the folders say:
  in the git dir of the store and of every worktree under `<git-common-dir>/worktrees/`, a `mortar-folder.json` (the
  folder record), `mortar-join.json` or `mortar-commit-files-pending` with no new-named file beside it is renamed to
  `wuji-folder.json`, `wuji-join.json` or `wuji-commit-files-pending`; with both there, the old one is left and named
  in the verb's report.
- **2. The hooks** (land, SPEC-land 06). Trigger: a hook in the store's hooks folder whose text is exactly what Wuji
  wrote before the rename (`#!/bin/sh` and `exec mortar guard-hook <name>`). It is rewritten to the new script; any
  other hook is left as it is. `ccwuji guard install` also counts the old script as Wuji's own, so a repeat install
  replaces it.
- **3. The refs** (oplog). Trigger: any ref under `refs/mortar/` or `refs/mortar-backup/`. Under the lock `rename`,
  each is moved to the same name under `refs/wuji/` and `refs/wuji-backup/`, as one op (WO-oplog-1). With no old
  ref the step takes no lock and writes nothing. With old refs while `<git-common-dir>/mortar/` is there and
  `<git-common-dir>/wuji/` is not (the folder step has not run), it is refused before the lock (FolderNotMoved),
  nothing created, since taking `rename` would make the new folder beside the old one; the cli answers it as a
  failure (exit 5), whose repeat runs the folder step first. In the op, each new ref
  created at the old one's value and each old ref deleted, expected olds given, in one transaction. The op's kind
  is `rename-refs`; only this step writes that kind, and only under `rename`. A kill part way is recovered under
  the same lock: after taking `rename` and before listing the old refs, the step settles each open intent of kind
  `rename-refs` as recover settles any intent (WO-oplog-1), and only those. Every other open intent belongs to the
  holder of its own lock (`join-<zone>`, `land`) and is left for that holder's recover, since its op may still be
  running. A repeat then moves nothing twice. An open `rename-refs` intent that recover cannot settle (some of its
  changing refs at `new` and some not: Mixed) stops the verb, refused (exit 3), since a repeat meets it again: the
  line names the op as open with its refs neither all moved nor all unmoved; next: ask the operator to settle op
  `<op id>` on `<its first ref>` (`ccwuji log --ref <that ref>` shows who moved it). Every other error of the step
  is a failure (exit 5), whose next is to repeat the same command. The op's actor is always `ccwuji`: the tool moves
  these refs and no caller asked, the step runs before the verb's folder and config are read, and a read-only verb
  that runs it has no actor of its own. So an agent's `ccwuji undo` never picks this op.
- **Who runs what.** oplog gives the folder step and the refs step as two functions; land gives the hook rewrite,
  since the guard's script is land's and oplog sits below land; cli runs the three in the order above.
- **What is not moved.** Trailers on commits already made (history is not rewritten; WO-oplog-4 reads them), a
  user's `merge=mortar-regenerate` attribute (SPEC-join reads it as `wuji-regenerate`) and an install from before
  the rename (SPEC-cli 07).
- **Tests.** ZUT: each step's trigger (old folder, new folder, both, neither; old files beside new; an old hook, a
  changed one; old refs left) as data. ZIT (oplog zone): the folder and refs steps on a store and refs laid out as
  `mr` 0.3.0 left them; a kill part way through the refs op, then a repeat, which closes the killed intent before
  its own op; a killed `rename-refs` intent beside another kind's open intent, the second left open; two runs at
  once. ZIT (land zone): the
  hook rewrite, a user's hook left alone. ZIT (cli zone): the three in order; a kill after the folder step, then a
  repeat with no `mortar` on PATH, which rewrites the hooks and then moves the refs. RIT (Nagatha): a repository made
  by `mr` 0.3.0 (its layout built by the test, or the 0.3.0 binary when the test can build it) joins, lands and
  publishes under `ccwuji` with no step by hand, and the guard still refuses a direct move of integration.

## Tests
- ZUT: record encode/decode, recovery decisions from (records, ref values) given as data, change-ID alphabet,
  lock-file contents and the staleness decision.
- RIT (Nagatha): kill between intent and transaction and after it, then recover; repeat with the same key
  moves once; undo refused after a foreign move.
- ZIT (oplog): undo of an op that created a ref under `refs/wuji/evidence/`, a restore naming such a ref, and an
  undo or restore that would create one, are each refused with the ref named and nothing moved.
