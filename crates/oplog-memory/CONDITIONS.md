# oplog-memory conditions

Setter and reader names: set_log_bytes, set_lock_text, set_pid_state, set_pid, set_host_name, set_clock_times, set_entropy, fail_once, log_bytes, lock_files.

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
