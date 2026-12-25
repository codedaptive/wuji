# oplog-files conditions

## Files::at

- Use common as the root of the log and locks paths — tests/store.rs::at
- Fill the store's old_folder_left with the old store folder while it exists and the new one does not, else None — tests/rename_layout.rs::old_folder_left

## Files::store

- Lend all six interfaces rooted in the same store — tests/store.rs::store

## Files::of_lock

- Root the locks folder at the lock file's own folder, the same store as at with the same log and lock paths, so a lock published at its path through at reads and removes through of_lock — tests/store.rs::of_lock
- Give old_folder_left None — tests/rename_layout.rs::old_folder_left

## OpLogFile::path

- Name common/wuji/oplog.jsonl — tests/log_file.rs::path

## OpLogFile::read

- Return None when there is no log — wuji-api contract::op_log_file::no_log_reads_none_and_visits_none
- Read appended records in order — wuji-api contract::op_log_file::appends_read_back_in_order
- Keep a torn tail before a subsequent append — wuji-api contract::op_log_file::append_after_a_torn_tail_starts_its_own_line
- Report Io when the log path is not a regular file — tests/log_file.rs::read

## OpLogFile::read_back

- Visit no lines when there is no log — wuji-api contract::op_log_file::no_log_reads_none_and_visits_none
- Visit newest first and stop when the visitor says false — wuji-api contract::op_log_file::read_back_is_newest_first_and_stops_on_false
- Report Io when the log path is not a regular file — tests/log_file.rs::read_back
- Return no records for empty input with a chunk size of 1 — src/lines_from_end_tests.rs::lines_from_end_cases[(b"", 1)]
- Return no records for empty input with a chunk size of 2 — src/lines_from_end_tests.rs::lines_from_end_cases[(b"", 2)]
- Return no records for empty input with a chunk size of 3 — src/lines_from_end_tests.rs::lines_from_end_cases[(b"", 3)]
- Return no records for empty input with a chunk size of 64 — src/lines_from_end_tests.rs::lines_from_end_cases[(b"", 64)]
- Read a complete record with a chunk size of 1 — src/lines_from_end_tests.rs::lines_from_end_cases[(b"a\n", 1)]
- Read a complete record with a chunk size of 2 — src/lines_from_end_tests.rs::lines_from_end_cases[(b"a\n", 2)]
- Read a complete record with a chunk size of 3 — src/lines_from_end_tests.rs::lines_from_end_cases[(b"a\n", 3)]
- Read a complete record with a chunk size of 64 — src/lines_from_end_tests.rs::lines_from_end_cases[(b"a\n", 64)]
- Read the torn tail before the complete record with a chunk size of 1 — src/lines_from_end_tests.rs::lines_from_end_cases[(b"a\nb", 1)]
- Read the torn tail before the complete record with a chunk size of 2 — src/lines_from_end_tests.rs::lines_from_end_cases[(b"a\nb", 2)]
- Read the torn tail before the complete record with a chunk size of 3 — src/lines_from_end_tests.rs::lines_from_end_cases[(b"a\nb", 3)]
- Read the torn tail before the complete record with a chunk size of 64 — src/lines_from_end_tests.rs::lines_from_end_cases[(b"a\nb", 64)]
- Read complete records newest first, skipping blank lines with a chunk size of 1 — src/lines_from_end_tests.rs::lines_from_end_cases[(b"a\n\nbb\nccc\n", 1)]
- Read complete records newest first, skipping blank lines with a chunk size of 2 — src/lines_from_end_tests.rs::lines_from_end_cases[(b"a\n\nbb\nccc\n", 2)]
- Read complete records newest first, skipping blank lines with a chunk size of 3 — src/lines_from_end_tests.rs::lines_from_end_cases[(b"a\n\nbb\nccc\n", 3)]
- Read complete records newest first, skipping blank lines with a chunk size of 64 — src/lines_from_end_tests.rs::lines_from_end_cases[(b"a\n\nbb\nccc\n", 64)]
- Skip blank lines across read boundaries — src/lines_from_end_tests.rs::lines_from_end_cases[b"\n\n".as_slice()]
- Read a torn tail and complete records newest first across read boundaries — src/lines_from_end_tests.rs::lines_from_end_cases[b"a\nb\nc"]
- Skip leading and internal blank lines across read boundaries — src/lines_from_end_tests.rs::lines_from_end_cases[b"\na\n\nb\n"]
- Assemble a long record across read boundaries — src/lines_from_end_tests.rs::lines_from_end_cases[b"abcdefghijk\nx\n"]
- Stop fetching chunks when the visitor stops — src/lines_from_end_tests.rs::lines_from_end_reads_lazily
- Surface seek failures — src/lines_from_end_tests.rs::lines_from_end_yields_io_errors[true]
- Surface read failures — src/lines_from_end_tests.rs::lines_from_end_yields_io_errors[false]

## OpLogFile::append

- Append records that read back in order — wuji-api contract::op_log_file::appends_read_back_in_order
- Start a new line after a torn tail and keep that tail — wuji-api contract::op_log_file::append_after_a_torn_tail_starts_its_own_line
- Sync the file and, except on Windows, its folder — tests/log_file.rs::append
- Report Io when the log path is not a regular file — tests/log_file.rs::append

## LockFiles::path

- Name the file under common/wuji/locks — tests/lock_files.rs::path

## LockFiles::publish

- Publish a name with its text — wuji-api contract::lock_files::publish_makes_the_name_readable
- Refuse an existing name without changing its text — wuji-api contract::lock_files::second_publish_is_false_and_keeps_the_text
- Two processes racing to publish one name have one winner and a complete record — tests/lock_files.rs::publish
- A path through the parent directory names the same lock — tests/lock_spelling.rs::held_lock_refuses_acquire_through_another_spelling_of_the_store[common.join("../common")]
- A Unix symlink to the store names the same lock — tests/lock_spelling.rs::held_lock_refuses_acquire_through_another_spelling_of_the_store[link]
- A case variant that resolves to the store names the same lock — tests/lock_spelling.rs::held_lock_refuses_acquire_through_another_spelling_of_the_store[upper]

## LockFiles::read

- Read published text — wuji-api contract::lock_files::publish_makes_the_name_readable
- Return None for an absent name — wuji-api contract::lock_files::read_of_an_absent_name_is_none

## LockFiles::remove

- Return true for a removal and false when already absent — wuji-api contract::lock_files::remove_is_true_then_false

## LockFiles::list

- List exactly the published, unremoved names in sorted order — wuji-api contract::lock_files::list_is_sorted_published_names_not_removed
- Hide temporary files left by interrupted publication — tests/lock_files.rs::list
- With no locks folder, answer empty without creating it — tests/lock_files.rs::list

## PidProbe::pid_alive

- Own pid is alive and agrees with pid_state — wuji-api contract::pid_probe::own_pid_is_alive_and_agrees_with_pid_state
- A live child is alive until it is reaped — tests/locks.rs::a_live_child_is_alive_until_it_is_reaped
- A reaped child is dead and pid zero is alive — tests/locks.rs::pid_probe_and_host_name_answer_from_the_system

## PidProbe::pid_state

- Own pid is alive and agrees with pid_alive — wuji-api contract::pid_probe::own_pid_is_alive_and_agrees_with_pid_state
- A live child is Alive until it is reaped, then Dead — tests/locks.rs::a_live_child_is_alive_until_it_is_reaped
- An exited unreaped child is Zombie — tests/zombie_holder.rs::unreaped_child_is_a_zombie
- Treat pid zero as alive without probing — src/kill_probe_alive_tests.rs::kill_probe_alive_reads_errno_and_skips_unfit_pids["pid 0"]
- Treat the maximum unsigned pid as alive without probing — src/kill_probe_alive_tests.rs::kill_probe_alive_reads_errno_and_skips_unfit_pids["pid u32::MAX"]
- Treat a pid just above the signed limit as alive without probing — src/kill_probe_alive_tests.rs::kill_probe_alive_reads_errno_and_skips_unfit_pids["pid i32::MAX + 1"]
- A successful probe answers alive — src/kill_probe_alive_tests.rs::kill_probe_alive_reads_errno_and_skips_unfit_pids["kill succeeds"]
- ESRCH answers dead — src/kill_probe_alive_tests.rs::kill_probe_alive_reads_errno_and_skips_unfit_pids["ESRCH"]
- EPERM answers alive — src/kill_probe_alive_tests.rs::kill_probe_alive_reads_errno_and_skips_unfit_pids["EPERM"]
- EINVAL answers alive — src/kill_probe_alive_tests.rs::kill_probe_alive_reads_errno_and_skips_unfit_pids["EINVAL"]
- Linux proc stat reports Z as Zombie and field 22 as the start — src/parse_proc_stat_tests.rs::state_and_start_follow_the_final_parenthesis
- Windows tasklist finds the requested pid — src/tasklist_pid_alive_tests.rs::tasklist_pid_alive_reads_the_pid_field["the pid's row"]
- A different tasklist pid does not match — src/tasklist_pid_alive_tests.rs::tasklist_pid_alive_reads_the_pid_field["another pid's row only"]
- Empty tasklist output on success means no match — src/tasklist_pid_alive_tests.rs::tasklist_pid_alive_reads_the_pid_field["empty stdout"]
- An English tasklist INFO line is not a match — src/tasklist_pid_alive_tests.rs::tasklist_pid_alive_reads_the_pid_field["english INFO line"]
- A comma in a tasklist INFO line does not create a match — src/tasklist_pid_alive_tests.rs::tasklist_pid_alive_reads_the_pid_field["INFO line with a comma"]
- Find the pid after a quoted image name containing a comma and quote — src/tasklist_pid_alive_tests.rs::tasklist_pid_alive_reads_the_pid_field["image name with comma and quote, its pid"]
- Reject another pid after a quoted image name containing a comma and quote — src/tasklist_pid_alive_tests.rs::tasklist_pid_alive_reads_the_pid_field["image name with comma and quote, other pid"]
- Find the pid after a leading BOM — src/tasklist_pid_alive_tests.rs::tasklist_pid_alive_reads_the_pid_field["leading BOM before the pid's row"]
- Keep the holder on a non-decimal tasklist pid — src/tasklist_pid_alive_tests.rs::tasklist_pid_alive_reads_the_pid_field["non-decimal PID field"]
- Keep the holder on an overflowing tasklist pid — src/tasklist_pid_alive_tests.rs::tasklist_pid_alive_reads_the_pid_field["PID field too big for u32"]
- Keep the holder on an unterminated tasklist quote — src/tasklist_pid_alive_tests.rs::tasklist_pid_alive_reads_the_pid_field["unterminated quote"]
- Keep the holder when tasklist fails with empty output — src/tasklist_pid_alive_tests.rs::tasklist_pid_alive_reads_the_pid_field["non-zero exit, empty stdout"]
- Do not match a prefix of another pid — src/tasklist_pid_alive_tests.rs::tasklist_pid_alive_reads_the_pid_field["pid as a prefix of another"]
- Find the pid despite a non-UTF-8 image name — src/tasklist_pid_alive_tests.rs::tasklist_pid_alive_reads_the_pid_field["non-UTF-8 image name, the pid's row"]
- Do not treat a single field as the pid column — src/tasklist_pid_alive_tests.rs::tasklist_pid_alive_reads_the_pid_field["row with one field"]
- Find the pid after a blank line and another tasklist row — src/tasklist_pid_alive_tests.rs::tasklist_pid_alive_reads_the_pid_field["pid's row after a blank line and another row"]
- Use a fallback Zombie answer without calling kill — src/decide_pid_state_tests.rs::decide_pid_state_stops_at_the_first_answer["sysctl zombie"]
- Use kill ESRCH as Dead when both process queries are inconclusive — src/decide_pid_state_tests.rs::decide_pid_state_stops_at_the_first_answer["ESRCH"]
- Use kill EPERM as Alive without a start when both process queries are inconclusive — src/decide_pid_state_tests.rs::decide_pid_state_stops_at_the_first_answer["EPERM"]
- Use the fallback start without calling kill — src/decide_pid_state_tests.rs::decide_pid_state_stops_at_the_first_answer["sysctl start"]
- Prefer the kernel start without calling the fallback or kill — src/decide_pid_state_tests.rs::decide_pid_state_stops_at_the_first_answer["pidinfo start"]
- Linux process data is inconclusive when empty — src/parse_proc_stat_tests.rs::malformed_or_missing_facts_are_inconclusive[""]
- Linux process data is inconclusive without a closing parenthesis — src/parse_proc_stat_tests.rs::malformed_or_missing_facts_are_inconclusive["42 (broken Z"]
- Linux process data is inconclusive without a start — src/parse_proc_stat_tests.rs::malformed_or_missing_facts_are_inconclusive["42 (no start) R 4"]
- Linux process data is inconclusive with a nonnumeric start — src/parse_proc_stat_tests.rs::malformed_or_missing_facts_are_inconclusive["42 (x) R 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 bad"]
- Linux process data is inconclusive with an unknown state — src/parse_proc_stat_tests.rs::malformed_or_missing_facts_are_inconclusive["42 (x) ? 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22"]
- Treat an unset Windows system root as no root — src/system32_program_tests.rs::system32_program_needs_an_absolute_root["unset"]
- Treat an empty Windows system root as no root — src/system32_program_tests.rs::system32_program_needs_an_absolute_root["empty"]
- Require an absolute Windows system root — src/system32_program_tests.rs::system32_program_needs_an_absolute_root["relative"]
- Resolve Windows programs only under an absolute system root — src/system32_program_tests.rs::system32_program_needs_an_absolute_root["absolute"]

## ThisProcess::pid

- Return the same pid on every call — wuji-api contract::this_process::pid_is_the_same_on_every_call

## ThisProcess::host_name

- Return one word without whitespace or control characters — wuji-api contract::this_process::host_name_is_one_clean_word
- Return the system host name — tests/locks.rs::pid_probe_and_host_name_answer_from_the_system

## Clock::unix_nanos

- Read nanoseconds since the epoch: past 2020-01-01, never back, and forward by at least a sleep — wuji-api contract::clock::unix_nanos_never_goes_back

## Clock::monotonic

- Advance by at least the requested sleep duration — wuji-api contract::clock::monotonic_advances_by_at_least_the_sleep

## Clock::sleep

- Advance monotonic time by at least the requested duration — wuji-api contract::clock::monotonic_advances_by_at_least_the_sleep
- Move the wall clock forward by at least a sleep — wuji-api contract::clock::unix_nanos_never_goes_back

## Entropy::fill

- Give different bytes on two fills — wuji-api contract::entropy::two_fills_differ

## oplog_path

- Name common/wuji/oplog.jsonl — tests/log_file.rs::path

## unix_now

- Return whole seconds since the Unix epoch — tests/clock.rs::unix_now

## host_name

- Return what the system hostname reports — tests/locks.rs::pid_probe_and_host_name_answer_from_the_system
- Refuse empty output as HostUnknown — src/parse_host_name_tests.rs::refuses_bad_output[b""]
- Refuse whitespace-only output as HostUnknown — src/parse_host_name_tests.rs::refuses_bad_output[b" \n"]
- Refuse a multiword host name as HostUnknown — src/parse_host_name_tests.rs::refuses_bad_output[b"two words\n"]
- Refuse an internal tab as HostUnknown — src/parse_host_name_tests.rs::refuses_bad_output[b"a\tb"]
- Refuse a control character as HostUnknown — src/parse_host_name_tests.rs::refuses_bad_output[b"a\x07b"]
- Refuse invalid UTF-8 as HostUnknown — src/parse_host_name_tests.rs::refuses_bad_output[b"\xff\xfe\n"]
- Trim surrounding whitespace — src/parse_host_name_tests.rs::trims_surrounding_whitespace
- Accept Unicode host names — src/parse_host_name_tests.rs::accepts_unicode
- Treat an unset Windows system root as no root — src/system32_program_tests.rs::system32_program_needs_an_absolute_root["unset"]
- Treat an empty Windows system root as no root — src/system32_program_tests.rs::system32_program_needs_an_absolute_root["empty"]
- Require an absolute Windows system root — src/system32_program_tests.rs::system32_program_needs_an_absolute_root["relative"]
- Resolve Windows programs only under an absolute system root — src/system32_program_tests.rs::system32_program_needs_an_absolute_root["absolute"]

## move_store_folder

- Move the old store and keep it usable — tests/rename_layout.rs::legacy_layout_moves_and_remains_usable
- Rename mortar-folder.json in the common git directory — tests/rename_layout.rs::legacy_layout_moves_and_remains_usable[(common, "mortar-folder.json")]
- Rename mortar-join.json in the common git directory — tests/rename_layout.rs::legacy_layout_moves_and_remains_usable[(common, "mortar-join.json")]
- Rename mortar-commit-files-pending in the common git directory — tests/rename_layout.rs::legacy_layout_moves_and_remains_usable[(common, "mortar-commit-files-pending")]
- Rename mortar-folder.json in the worktree git directory — tests/rename_layout.rs::legacy_layout_moves_and_remains_usable[(&common.join("worktrees/a"), "mortar-folder.json")]
- Rename mortar-join.json in the worktree git directory — tests/rename_layout.rs::legacy_layout_moves_and_remains_usable[(&common.join("worktrees/a"), "mortar-join.json")]
- Rename mortar-commit-files-pending in the worktree git directory — tests/rename_layout.rs::legacy_layout_moves_and_remains_usable[(&common.join("worktrees/a"), "mortar-commit-files-pending")]
- Refuse both store folders without changing either guard — tests/rename_layout.rs::both_folders_refuse_without_changing_layout
- Leave unchanged mortar-folder.json in the common git directory — tests/rename_layout.rs::both_folders_refuse_without_changing_layout[(common, "mortar-folder.json")]
- Leave unchanged mortar-join.json in the common git directory — tests/rename_layout.rs::both_folders_refuse_without_changing_layout[(common, "mortar-join.json")]
- Leave unchanged mortar-commit-files-pending in the common git directory — tests/rename_layout.rs::both_folders_refuse_without_changing_layout[(common, "mortar-commit-files-pending")]
- Leave unchanged mortar-folder.json in the worktree git directory — tests/rename_layout.rs::both_folders_refuse_without_changing_layout[(&common.join("worktrees/a"), "mortar-folder.json")]
- Leave unchanged mortar-join.json in the worktree git directory — tests/rename_layout.rs::both_folders_refuse_without_changing_layout[(&common.join("worktrees/a"), "mortar-join.json")]
- Leave unchanged mortar-commit-files-pending in the worktree git directory — tests/rename_layout.rs::both_folders_refuse_without_changing_layout[(&common.join("worktrees/a"), "mortar-commit-files-pending")]
- Leave and report each old file that already has a new-named peer — tests/rename_layout.rs::files_with_new_names_leave_old_and_report_them
- A racing rename already completed by another process counts as moved — tests/rename_race.rs::two_processes_race_the_legacy_move
- Do nothing when neither old folder nor old-named files exist — tests/rename_layout.rs::move_store_folder
- Rename a file with only the old name — src/decide_file_action_tests.rs::each_layout_decides_its_action["old only"]
- Do nothing for a file with only the new name — src/decide_file_action_tests.rs::each_layout_decides_its_action["new only"]
- Leave the old file when both names exist — src/decide_file_action_tests.rs::each_layout_decides_its_action["both"]
- Do nothing when neither file exists — src/decide_file_action_tests.rs::each_layout_decides_its_action["neither"]
- Move the store when only the old folder exists — src/decide_folder_action_tests.rs::each_layout_decides_its_action["old only"]
- Do nothing when only the new folder exists — src/decide_folder_action_tests.rs::each_layout_decides_its_action["new only"]
- Report both store folders when both exist — src/decide_folder_action_tests.rs::each_layout_decides_its_action["both"]
- Do nothing when neither folder exists — src/decide_folder_action_tests.rs::each_layout_decides_its_action["neither"]
- Accept a failed rename when old is gone and new exists — src/rename_lost_race_tests.rs::only_old_gone_and_new_there_is_a_lost_race["old gone, new there"]
- Reject a failed rename when only old exists — src/rename_lost_race_tests.rs::only_old_gone_and_new_there_is_a_lost_race["old there, new gone"]
- Reject a failed rename when both exist — src/rename_lost_race_tests.rs::only_old_gone_and_new_there_is_a_lost_race["both there"]
- Reject a failed rename when neither exists — src/rename_lost_race_tests.rs::only_old_gone_and_new_there_is_a_lost_race["neither there"]

## old_folder_left

- Return the old folder only when it exists and the new folder does not — tests/rename_layout.rs::old_folder_left
