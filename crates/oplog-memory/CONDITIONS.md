# oplog-memory conditions

Setter and reader names: set_log_bytes, set_lock_text, set_pid_state, set_pid, set_host_name, set_clock_times, set_entropy, fail_once, fail_release_once, fail_change_id_once, log_bytes, lock_files, hold_lock, set_open_intent, set_unix_now.

## LogMemory::new

- Start with an empty log and the clock at 1767225600 seconds — src/log_memory_new_tests.rs::new

## LogMemory::hold_lock

- Set the holder whose Oplog lock prevents apply — src/log_memory_hold_lock_tests.rs::hold_lock

## LogMemory::set_open_intent

- Append an open intent with its moves and values — src/log_memory_set_open_intent_tests.rs::set_open_intent

## LogMemory::set_unix_now

- Set the closing time without changing the intent time — src/log_memory_set_unix_now_tests.rs::set_unix_now

## LogMemory::set_host_name

- Answer memory by default and the set name after — src/log_memory_set_host_name_tests.rs::set_host_name

## LogMemory::fail_once

- Fail only the next call of the named method returning OplogError — src/log_memory_fail_once_tests.rs::fail_once

## LogMemory::fail_change_id_once

- Make only the next new_change_id answer the set ChangeIdError, leaving the counter unchanged — src/log_memory_fail_change_id_once_tests.rs::fail_change_id_once

## LogMemory::fail_release_once

- Fail only the next release of the named lock with the set LockError, keeping the lock held unless the error is NotOurs with no holder; releases of other locks neither fail nor use it up — src/log_memory_fail_release_once_tests.rs::other_lock_nested
- Keep one fault per lock: a fault for another lock is kept beside it, and setting the same lock again replaces its fault — src/log_memory_fail_release_once_tests.rs::faults_for_two_locks, src/log_memory_fail_release_once_tests.rs::fault_for_same_lock_is_replaced

## intent

- Copy the operation fields and moves, set Intent with no result, and retain the input values — src/intent_tests.rs::intent

## LogMemory::check_failure

- Succeed twice when no failures are queued — src/log_memory_check_failure_tests.rs::check_failure[none_queued]
- Leave another method's failure queued — src/log_memory_check_failure_tests.rs::check_failure[other_method]
- Return a method's queued failures in order, then succeed — src/log_memory_check_failure_tests.rs::check_failure[queued_in_order]

## LogMemory::close

- Record Moved as Done with the closing time and values — src/log_memory_close_tests.rs::close[moved]
- Record NotMoved as Failed with the closing time and values — src/log_memory_close_tests.rs::close[not_moved]
- Record Stale as Failed with the closing time and values — src/log_memory_close_tests.rs::close[stale]
- Record StepRefused as Failed with the closing time and values — src/log_memory_close_tests.rs::close[step_refused]

## LogMemory::lock

- Recover access to state after the mutex is poisoned — src/log_memory_lock_tests.rs::lock

## LogOps::apply (LogMemory)

- Move refs and record Done — wuji-api contract::log_ops::apply_moves_its_refs_and_reads_back_done
- Return Repeated for a done key — wuji-api contract::log_ops::same_key_again_answers_repeated
- Pass over a remote-marked done record with the same key; Repeated answers only for the first local done record — tests/remote_done_not_repeated.rs::remote_done_not_repeated
- Report Stale without moving any ref — wuji-api contract::log_ops::stale_old_value_moves_nothing
- Refuse under a held Oplog lock without logging — src/log_memory_hold_lock_tests.rs::hold_lock

## LogOps::apply_with_values (LogMemory)

- Keep values with the record — wuji-api contract::log_ops::values_read_back_with_their_record

## LogOps::apply_protected (LogMemory)

- Refuse a backward move — wuji-api contract::log_ops::protected_ref_moved_backward_is_refused
- Reject a non-full ref with BadMove before recording or moving refs — src/apply_core_tests.rs::apply_protected[bad_move]
- Reject a full ref with invalid format before recording or moving refs — src/apply_core_tests.rs::apply_protected[bad_name]
- Check all moves before protection so BadMove wins over Protected — src/apply_core_tests.rs::apply_protected[before_protection]

## LogOps::apply_protected_with_values (LogMemory)

- Return Repeated and the original values before checking protection — src/apply_core_tests.rs::apply_protected_with_values

## LogOps::apply_protected_with_step (LogMemory)

- Run the step after intent and record refusal without moving refs — src/apply_core_tests.rs::apply_protected_with_step

## LogOps::recover (LogMemory)

- Close an intent at its new tip once as Done — src/recover_tests.rs::recover[true]
- Close an unmoved intent once as Failed with NotMoved — src/recover_tests.rs::recover[false]
- Leave a half-moved intent open and report Mixed with every move and actual on each recovery — src/recover_tests.rs::recover_mixed[alone]
- Close a later unmoved intent as Failed even when the first answers Mixed — src/recover_tests.rs::recover_mixed[beside_failed]
- On a Mixed intent, answer RecoverStopped with that intent left open; closed holds the intents it closed, in log order — src/recover_tests.rs::recover_mixed[beside_failed_and_done]
- On a release failure after intents settle, answer the lock error with their records in closed — src/recover_tests.rs::recover_release_fault
- Answer a queued failure with closed empty — src/log_memory_fail_once_tests.rs::fail_once
- Leave a remote-marked intent open, moved or not — src/recover_tests.rs::recover_leaves_remote_intent[not moved alone], src/recover_tests.rs::recover_leaves_remote_intent[moved alone]
- Close an unmarked intent and leave a remote-marked intent beside it open — src/recover_tests.rs::recover_leaves_remote_intent[not moved beside unmarked], src/recover_tests.rs::recover_leaves_remote_intent[moved beside unmarked]

## LogOps::with_lock_waiting (LogMemory)

- Run work and release the lock — wuji-api contract::log_ops::free_lock_runs_the_work_and_is_free_after
- Report the holder without running work — wuji-api contract::log_ops::held_lock_answers_its_holder
- Release the lock on work error and free it for the next taker — src/impl_log_ops_tests.rs::with_lock_notifying

## LogOps::with_lock_notifying (LogMemory)

- Notify Oplog once with the holder and refuse the work, naming oplog.lock — src/impl_log_ops_tests.rs::with_lock_notifying
- Do not notify a queued lock asked with zero wait — src/impl_log_ops_tests.rs::folders_zero_wait_does_not_notify
- Notify a queued lock asked with a positive wait — src/impl_log_ops_tests.rs::folders_positive_wait_notifies
- Notify join-<zone> asked with a positive wait, naming join-z.lock — src/impl_log_ops_tests.rs::join_positive_wait_notifies
- Notify folder-<id> asked with a positive wait, naming folder-f.lock — src/impl_log_ops_tests.rs::folder_positive_wait_notifies
- Do not notify Land, and name its file land.lock — src/impl_log_ops_tests.rs::land_does_not_notify_and_names_its_file
- Answer Lock(BadName) for a bad folder id without running the work — src/impl_log_ops_tests.rs::bad_folder_id_is_bad_name
- Run the work, then answer Lock(<the set error>) when a release fault is set for that lock and the work succeeded — src/log_memory_fail_release_once_tests.rs::work_ok
- Answer the work's error over a set release fault, and use the fault up — src/log_memory_fail_release_once_tests.rs::work_err_gone
- Keep the lock held after a failed release whose lock file is still there, so the next taker is answered Held — src/log_memory_fail_release_once_tests.rs::work_ok
- Free the lock after a failed release answering NotOurs with no holder (the lock file was already gone) — src/log_memory_fail_release_once_tests.rs::file_gone, src/log_memory_fail_release_once_tests.rs::work_err_gone
- Release another lock, flat or nested in the faulted lock's work, without failing or using the fault up — src/log_memory_fail_release_once_tests.rs::other_lock_flat, src/log_memory_fail_release_once_tests.rs::other_lock_nested
- Spend the faulted lock's fault on its own release, so a later release of another lock answers Ok and the faulted lock can be taken again — src/log_memory_fail_release_once_tests.rs::fault_spent_before_another_lock

## LogOps::open_intent (LogMemory)

- Answer None for an unknown id — wuji-api contract::log_ops::unknown_op_id_has_no_open_intent
- Return moves only until closure — src/recover_tests.rs::recover

## LogOps::read_op_log (LogMemory)

- Return intent then closing record — src/log_memory_set_unix_now_tests.rs::set_unix_now

## LogOps::read_valued_log (LogMemory)

- Return the values with their record — wuji-api contract::log_ops::values_read_back_with_their_record

## LogOps::new_op_id (LogMemory)

- Give distinct op ids — wuji-api contract::log_ops::two_op_ids_and_two_change_ids_differ
- Not advance on a faulted change id — src/log_memory_fail_change_id_once_tests.rs::fail_change_id_once

## LogOps::new_change_id (LogMemory)

- Give distinct change ids — wuji-api contract::log_ops::two_op_ids_and_two_change_ids_differ
- Answer a set fault once, then give the next id as if the faulted call never ran — src/log_memory_fail_change_id_once_tests.rs::fail_change_id_once

## LogOps::unix_now (LogMemory)

- Read the set clock in whole seconds — src/log_memory_set_unix_now_tests.rs::set_unix_now

## LogOps::pids (LogMemory)

- Report the own pid 1 alive without a start time, and any unset pid Dead — src/log_memory_new_tests.rs::new

## LogOps::undo, restore, lock_path (LogMemory)

- Undo and restore run the twins' steps over records without a remote mark — tests/contract.rs::log_ops::undo_puts_the_moved_ref_back, tests/contract.rs::log_ops::restore_puts_refs_back_to_an_ops_values
- lock_path answers lock_file_name's relative path — tests/contract.rs::log_ops::lock_path_names_the_lock_file
- lock_path gives land.lock for Land and join-gitio.lock for Join("gitio"), and refuses Join("a/b") with BadName — src/lock_path_tests.rs

## LogOps::move_old_refs (LogMemory)

- Under the rename lock it first settles open rename-refs intents only, other intents left open — tests/move_old_refs.rs::move_old_refs[open rename-refs intent settled first]
- None with no old refs, folder set or not; no record, refs unchanged — tests/move_old_refs.rs::move_old_refs[no old refs], [no old refs, old folder left]
- FolderNotMoved naming the set folder when old refs exist; refs and log unchanged — tests/move_old_refs.rs::move_old_refs[old refs, old folder left]
- Lock(Held) naming the holder when another holds rename — tests/move_old_refs.rs::move_old_refs[old refs, rename lock held]
- One Done rename-refs op by the actor, key rename-refs: and each old name=oid; refs under refs/wuji/ and refs/wuji-backup/, old names gone; a repeat answers None — tests/move_old_refs.rs::move_old_refs[old refs]

## LogOps::clear_dead_locks (LogMemory)

- No locks clear to an empty list — tests/clear_dead_locks.rs::clear_dead_locks[no locks]
- A holder on this host whose pid is Dead, Zombie or alive with another start is cleared, its file name answered — tests/clear_dead_locks.rs::clear_dead_locks[dead], [zombie], [pid used again]
- A live holder, or one on another host, refuses Held naming it — tests/clear_dead_locks.rs::clear_dead_locks[alive], [other host]
- Dead locks answer sorted by file name — tests/clear_dead_locks.rs::clear_dead_locks[two dead]
- One live lock refuses Held and removes nothing — tests/clear_dead_locks.rs::clear_dead_locks[one dead, one alive]
- A lock the caller holds is untouched — tests/clear_dead_locks.rs::clear_dead_locks[dead but held by the caller]
- Keep a lock whose holder was replaced since the first judge — src/clear_dead_locks_retake_tests.rs[replaced holder]
- Keep a lock whose record changed since the first judge, even when its holder is still dead — src/clear_dead_locks_retake_tests.rs[record changed]
- Answer Held and keep the lock when a holder judged dead is alive at the retake — src/clear_dead_locks_retake_tests.rs[judged dead now live]

## LogOps::check_restore_ref_names, read_ref_value (LogMemory)

- Answer as wuji_api's functions over its git — tests/contract.rs::log_ops::restore_ref_names_must_be_full, tests/contract.rs::log_ops::ref_value_is_its_id_or_none

## LogMemory::set_pid_state

- Sets the state the probe and clear_dead_locks read; unset pids are Dead — tests/clear_dead_locks.rs::clear_dead_locks

## Memory::new

- Start with no log or locks and use common for message paths — src/memory_new_tests.rs::new
- Start unix_nanos at 2026-01-01T00:00:00Z (1767225600 s in nanoseconds) and monotonic at zero — src/memory_new_tests.rs::new
- Treat an unknown pid as Dead and the own pid as alive — src/memory_new_tests.rs::new

## Memory::store

- Lend all six interfaces over the same memory state — src/memory_store_tests.rs::store

## OpLogFile::path

- Name the log under the given common directory — src/impl_op_log_file_tests.rs::path

## OpLogFile::read

- Return None when no log exists — wuji-api contract::op_log_file::no_log_reads_none_and_visits_none
- Read appended records in order — wuji-api contract::op_log_file::appends_read_back_in_order
- Keep a torn tail before a subsequent append — wuji-api contract::op_log_file::append_after_a_torn_tail_starts_its_own_line

## OpLogFile::read_back

- Visit nothing when no log exists — wuji-api contract::op_log_file::no_log_reads_none_and_visits_none
- Visit newest lines first and stop when the visitor says false — wuji-api contract::op_log_file::read_back_is_newest_first_and_stops_on_false

## OpLogFile::append

- Append records that read back in order — wuji-api contract::op_log_file::appends_read_back_in_order
- Start a new line after a torn tail and keep that tail — wuji-api contract::op_log_file::append_after_a_torn_tail_starts_its_own_line

## LockFiles::path

- Name a lock in the given common directory's locks folder — src/impl_lock_files_tests.rs::path

## LockFiles::publish

- Publish a name with its text — wuji-api contract::lock_files::publish_makes_the_name_readable
- Refuse an existing name without changing its text — wuji-api contract::lock_files::second_publish_is_false_and_keeps_the_text

## LockFiles::read

- Read published text — wuji-api contract::lock_files::publish_makes_the_name_readable
- Return None for an absent name — wuji-api contract::lock_files::read_of_an_absent_name_is_none

## LockFiles::remove

- Return true for a removal and false when already absent — wuji-api contract::lock_files::remove_is_true_then_false

## LockFiles::list

- List exactly the published, unremoved names in sorted order — wuji-api contract::lock_files::list_is_sorted_published_names_not_removed

## PidProbe::pid_alive

- Own pid is alive and agrees with pid_state — wuji-api contract::pid_probe::own_pid_is_alive_and_agrees_with_pid_state

## PidProbe::pid_state

- Own pid is alive and agrees with pid_alive — wuji-api contract::pid_probe::own_pid_is_alive_and_agrees_with_pid_state

## ThisProcess::pid

- Return the same pid on every call — wuji-api contract::this_process::pid_is_the_same_on_every_call

## ThisProcess::host_name

- Return one word without whitespace or control characters — wuji-api contract::this_process::host_name_is_one_clean_word

## Clock::unix_nanos

- Read nanoseconds since the epoch: past 2020-01-01, never back, and forward by at least a sleep — wuji-api contract::clock::unix_nanos_never_goes_back
- Advance by the requested sleep duration — src/impl_clock_tests.rs::sleep

## Clock::monotonic

- Advance by at least the requested sleep duration — wuji-api contract::clock::monotonic_advances_by_at_least_the_sleep
- Advance by exactly the requested sleep duration — src/impl_clock_tests.rs::sleep

## Clock::sleep

- Advance both clock times by the requested duration without waiting — src/impl_clock_tests.rs::sleep
- Move the wall clock forward by at least a sleep — wuji-api contract::clock::unix_nanos_never_goes_back

## Entropy::fill

- Give different bytes on two fills — wuji-api contract::entropy::two_fills_differ

## Memory::set_log_bytes

- Set exact bytes including a torn tail or unreadable line — src/memory_set_log_bytes_tests.rs::set_log_bytes

## Memory::set_lock_text

- Set a named lock file's text — src/memory_set_lock_text_tests.rs::set_lock_text

## Memory::set_pid_state

- Set a pid to Alive with its start — src/memory_set_pid_state_tests.rs::set_pid_state[PidState::Alive(Some(8))]
- Set a pid to Zombie and report it as not alive — src/memory_set_pid_state_tests.rs::set_pid_state[PidState::Zombie]
- Set a pid to Alive without a start — src/memory_set_pid_state_tests.rs::set_pid_state[PidState::Alive(None)]
- Set a pid to Dead and report it as not alive — src/memory_set_pid_state_tests.rs::set_pid_state[PidState::Dead]

## Memory::set_pid

- Set this process's pid and make it alive — src/memory_set_pid_tests.rs::set_pid

## Memory::set_host_name

- Set a valid host name — src/memory_set_host_name_tests.rs::set_host_name
- Report HostUnknown for an empty host name — src/memory_set_host_name_tests.rs::set_host_name[Ok("")]
- Report HostUnknown for a host name containing a space — src/memory_set_host_name_tests.rs::set_host_name[Ok("two words")]
- Report HostUnknown for a host name containing NUL — src/memory_set_host_name_tests.rs::set_host_name[Ok("a\0b")]
- Report HostUnknown for a missing host name — src/memory_set_host_name_tests.rs::set_host_name[Err("missing")]

## Memory::set_clock_times

- Set unix nanoseconds and monotonic time independently — src/memory_set_clock_times_tests.rs::set_clock_times

## Memory::set_entropy

- Supply the next bytes or a failure — src/memory_set_entropy_tests.rs::set_entropy

## Memory::fail_once

- Return the given error on the next call of the named method only — src/memory_fail_once_tests.rs::fail_once

## Memory::log_bytes

- Read back exact log bytes, including a torn tail — src/memory_log_bytes_tests.rs::log_bytes

## Memory::lock_files

- Read back lock names and their text — src/memory_lock_files_tests.rs::lock_files

## LogOps::close_intent (LogMemory)

- Failed appends NotMoved with the given refs, keeping the remote mark, at the set clock — src/impl_log_ops_tests.rs::close_intent["missing ref"], src/impl_log_ops_tests.rs::close_intent["present ref"]
- An unknown op id answers NotOpen — src/impl_log_ops_tests.rs::close_intent

## LogOps::read_marked_log (LogMemory)

- Answer every record with its mark and values, in order, with no torn lines — src/impl_log_ops_tests.rs::read_marked_log

## LogOps::with_lock (LogMemory)

- Run the work under the named lock and release it — wuji-api contract::log_ops::with_lock_runs_work_and_releases_the_lock
- Name the holder when the lock is held — wuji-api contract::log_ops::with_lock_names_the_holder

## LogOps::open_remote_intent (LogMemory)

- Open a marked intent, then answer closed, then repeated, for the same key — wuji-api contract::log_ops::remote_intent_is_open_then_closed_then_repeated
- Write the intent with the remote mark, which its close keeps, as read_marked_log reads back — src/impl_log_ops_tests.rs::read_marked_log

## LogOps::host_name (LogMemory)

- Answer memory by default and the set name after — src/log_memory_set_host_name_tests.rs::set_host_name
