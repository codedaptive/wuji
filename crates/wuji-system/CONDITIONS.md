# wuji-system conditions

## read

- Return every byte of the file — tests/contract.rs::file_system::write_whole_then_read_gives_the_bytes_back
- Return None for a missing path — tests/contract.rs::file_system::read_list_and_entry_of_nothing_answer_none
- Follow a link to a file — tests/contract.rs::file_system::read_follows_a_link_to_a_file
- Only NotFound becomes None; propagate other errors — src/optional_tests.rs::optional_only_maps_not_found_to_none

## write_whole

- Create parent folders and replace the bytes on a second write — tests/contract.rs::file_system::write_whole_then_read_gives_the_bytes_back

## append_line

- Start a new line after a torn tail and create a missing file and parent folders — tests/contract.rs::file_system::append_line_after_a_torn_tail_starts_its_own_line
- Append without a blank line after an intact line — tests/append_line.rs::append_line_writes_each_line_on_its_own["full line"]
- Create the log and terminate every appended line with a newline — tests/append_line.rs::append_line_writes_each_line_on_its_own["three appends"]

## remove_file

- Return true for the first removal and false for a repeat — tests/contract.rs::file_system::remove_file_and_remove_tree_answer_true_then_false

## rename

- Move a file — tests/contract.rs::file_system::rename_moves_a_file
- Refuse replacement of a nonempty folder, os error 66 on macOS — tests/rename.rs::rename_refuses_a_nonempty_folder_in_the_way

## create_dir_all

- Create a directory that entry reports as Folder — tests/contract.rs::file_system::entry_tells_a_file_a_folder_and_a_link_apart

## list

- Return names in sorted order — tests/contract.rs::file_system::list_is_sorted
- Return None for a missing path — tests/contract.rs::file_system::read_list_and_entry_of_nothing_answer_none
- List the contents of a linked folder — tests/contract.rs::file_system::list_follows_a_link_to_a_folder
- Return an empty list after removing the last file — tests/contract.rs::file_system::list_of_a_folder_after_its_last_file_goes_is_empty

## entry

- Distinguish files, folders and links without following the final link — tests/contract.rs::file_system::entry_tells_a_file_a_folder_and_a_link_apart
- Return None for a missing path — tests/contract.rs::file_system::read_list_and_entry_of_nothing_answer_none
- Do not report a link after removal or replacement — tests/contract.rs::file_system::a_removed_or_overwritten_link_no_longer_shows
- Return PermissionDenied below an unsearchable parent — tests/entry_denied.rs::entry_under_an_unsearchable_parent_is_a_permission_error

## remove_tree

- Remove the subtree once, returning true and then false with nothing left — tests/contract.rs::file_system::remove_file_and_remove_tree_answer_true_then_false

## clone_tree

- A successful clone holds the source files and a repeat returns Kept; a refusal leaves no files; a missing source returns Absent — tests/contract.rs::file_system::clone_tree_target_holds_the_source_files
- Report Shared for a macOS clone and Absent for missing output without creating it — tests/clone_tree.rs::clone_tree_shares_output_and_keeps_each_sides_changes
- Changes on either side of a macOS clone leave the other side unchanged — tests/clone_tree.rs::clone_tree_shares_output_and_keeps_each_sides_changes
- A repeat keeps the request's changed build output — tests/clone_tree.rs::clone_tree_shares_output_and_keeps_each_sides_changes
- Copy nested files independently on Windows and report Copied — tests/clone_tree.rs::clone_tree_copies_output_on_windows
- Skip junctions inside the Windows source without touching their targets — tests/clone_tree.rs::clone_tree_copies_output_on_windows
- A failed Windows copy removes partial output so a retry can copy it — tests/clone_tree.rs::clone_tree_copies_output_on_windows
- Keep existing Windows output on repeat — tests/clone_tree.rs::clone_tree_copies_output_on_windows
- Create a missing destination root for a clone — tests/clone_tree.rs::clone_tree_names_the_holder_it_cannot_make["missing folder root"]
- Clone through a writable destination ancestor without read permission — tests/clone_tree.rs::clone_tree_permission_outcomes["search-only folder ancestor"]
- Clone through a search-only source ancestor — tests/clone_tree.rs::clone_tree_permission_outcomes["search-only parent ancestor"]
- Report Absent when the source cannot be looked up — tests/clone_tree.rs::clone_tree_permission_outcomes["parent can't be looked up"]
- Refuse a visible but inaccessible source with the permission error — tests/clone_tree.rs::clone_tree_permission_outcomes["seen but can't be opened"]
- Report a clone refusal when the destination holder lacks search permission — tests/clone_tree.rs::clone_tree_permission_outcomes["folder ancestor without search"]
- Name the holder that cannot be made below an inaccessible ancestor — tests/clone_tree.rs::clone_tree_permission_outcomes["deeper folder ancestor without search"]
- Report File exists for an unreadable file in place of the destination holder — tests/clone_tree.rs::clone_tree_permission_outcomes["unreadable file as the holder"]
- Refuse a file at the destination holder naming the path and File exists — tests/clone_tree.rs::clone_tree_names_the_holder_it_cannot_make["file at build"]
- Refuse a file above the destination holder with Not a directory — tests/clone_tree.rs::clone_tree_names_the_holder_it_cannot_make["file at a"]
- Never create output through a linked source ancestor — tests/clone_tree.rs::clone_tree_refuses_an_ancestor_symlink["parent's build"]
- Leave the target of a linked destination ancestor empty — tests/clone_tree.rs::clone_tree_refuses_an_ancestor_symlink["folder's build"]
- Stop at a nested destination link naming its full relative path — tests/clone_tree.rs::clone_tree_refuses_an_ancestor_symlink["folder's a/b"]
- Refuse every Linux clone without falling back to a byte copy — tests/clone_tree.rs::clone_tree_refuses_every_clone_on_linux
- Refuse a destination root that cannot be opened for reasons other than absence — tests/clone_tree.rs::clone_tree_refuses_a_folder_root_it_cannot_open

## measure_tree

- Count written bytes except for skipped top-level names — tests/contract.rs::file_system::measure_tree_counts_what_was_written
- Count a link by the length of its target text — tests/contract.rs::file_system::measure_tree_counts_a_link_as_its_target_text
- Return the newest entry time, or none for a missing or empty folder — tests/contract.rs::file_system::measure_tree_newest_is_the_newest_entry
- Count a directory junction as the length of its read_link target text and walk nothing below it — tests/measure_junction.rs::measure_tree_counts_a_junction_as_its_target_text_and_walks_nothing
- Count a junction's own modified time in newest, never its target's — tests/measure_junction.rs::measure_tree_counts_a_junction_as_its_target_text_and_walks_nothing
- Answer an error other than not found with its kind kept and text `<entry path>: <io text>`, naming the root when the root is unreadable — tests/measure_tree_errors.rs::measure_tree_answers_errors_naming_the_entry_that_failed["unreadable root"]
- Answer an error other than not found with its kind kept and text `<entry path>: <io text>`, naming a folder below whose listing is refused — tests/measure_tree_errors.rs::measure_tree_answers_errors_naming_the_entry_that_failed["unreadable subfolder"]

## free_bytes

- Multiply available blocks by fragment size on non-macOS Unix — src/space/block_bytes_tests.rs::block_bytes_multiplies_and_saturates_at_u64_max["a thousand 4 KiB blocks"]
- Zero available blocks give zero bytes — src/space/block_bytes_tests.rs::block_bytes_multiplies_and_saturates_at_u64_max["no blocks"]
- A zero block size gives zero bytes — src/space/block_bytes_tests.rs::block_bytes_multiplies_and_saturates_at_u64_max["a zero block size"]
- Preserve an exact product of u64::MAX — src/space/block_bytes_tests.rs::block_bytes_multiplies_and_saturates_at_u64_max["u64::MAX one-byte blocks"]
- Saturate a product above u64::MAX instead of wrapping — src/space/block_bytes_tests.rs::block_bytes_multiplies_and_saturates_at_u64_max["one past half of u64::MAX times two saturates"]
- Saturate a product of two 2^32 factors — src/space/block_bytes_tests.rs::block_bytes_multiplies_and_saturates_at_u64_max["2^32 blocks of 2^32 bytes saturates"]
- Refuse a NUL in the path before querying, on every platform — tests/free_bytes.rs::free_bytes_refuses_a_nul_in_the_path
- free_bytes is at least what statvfs leaves on macOS — tests/free_bytes.rs::free_bytes_is_at_least_what_statvfs_leaves_on_macos
- Match the free capacity the system reports: on Linux equal to statvfs's available blocks times fragment size — tests/free_bytes.rs::free_bytes_equals_statvfs_on_linux
- free_bytes equals the bytes the caller may write on Windows — tests/free_bytes.rs::free_bytes_is_what_the_caller_may_write_on_windows
- Report a missing or nonnumeric macOS capacity rather than assuming zero — src/space/volume_available_capacity_tests.rs::capacity_result_maps_system_replies["missing"]
- Report a missing or nonnumeric macOS capacity rather than assuming zero — src/space/volume_available_capacity_tests.rs::capacity_result_maps_system_replies["not a number"]
- Refuse a macOS capacity that does not fit a signed 64-bit integer — src/space/volume_available_capacity_tests.rs::capacity_result_maps_system_replies["out of range"]
- Refuse a negative macOS capacity naming the value — src/space/volume_available_capacity_tests.rs::capacity_result_maps_system_replies["negative"]

## volume_of

- Return the device containing the path — tests/volume_of.rs::volume_of_names_the_device_a_path_lives_on
- Distinguish paths on different volumes: each path answers its own device, /dev's as its own st_dev — tests/volume_of.rs::volume_of_names_the_device_a_path_lives_on

## run

- Return the exit code and stderr — tests/contract.rs::runner::exit_code_and_output_come_back
- Return TimedOut with the supplied limit when a run exceeds it — tests/contract.rs::runner::past_its_limit_is_ended_as_a_timeout
- Keep waiting after the leader is reaped while the pipe is open — src/run/decide_formatter_end_tests.rs::wait_with_the_leader_reaped_does_not_end
- Keep waiting while the leader has not been reaped — src/run/decide_formatter_end_tests.rs::wait_with_the_leader_not_reaped_does_not_end
- Report Exited on completion — src/run/decide_formatter_end_tests.rs::done_is_exited
- Report ExitedPipeHeld if the leader was reaped but the pipe remains open at the limit — src/run/decide_formatter_end_tests.rs::kill_with_the_leader_reaped_is_exited_with_the_pipe_held
- Report TimedOut at the limit if the leader has not been reaped — src/run/decide_formatter_end_tests.rs::kill_with_the_leader_not_reaped_is_timed_out
- Wait for a newly started process inside the limit — src/run/decide_formatter_wait_tests.rs::just_started_inside_the_limit_waits
- Keep waiting one millisecond before the limit — src/run/decide_formatter_wait_tests.rs::one_millisecond_before_the_limit_waits
- Kill a process still running at the limit — src/run/decide_formatter_wait_tests.rs::running_at_the_limit_is_killed
- Kill a process still running past the limit — src/run/decide_formatter_wait_tests.rs::running_past_the_limit_is_killed
- Accept a completed exit even past the limit — src/run/decide_formatter_wait_tests.rs::an_exit_past_the_limit_is_done
- Accept an exit inside the limit — src/run/decide_formatter_wait_tests.rs::an_exit_inside_the_limit_is_done
- Kill a running process immediately for a zero limit — src/run/decide_formatter_wait_tests.rs::a_zero_limit_kills_a_run_not_exited
- Do not signal the group while waiting when the leader is running and no signal has been sent — src/run/decide_group_kill_tests.rs::running_not_killed_waiting_is_not_signalled
- Signal the group at the limit when the leader is running and no signal has been sent — src/run/decide_group_kill_tests.rs::running_not_killed_at_the_limit_is_signalled
- Do not signal the group on completion when the leader is running and no signal has been sent — src/run/decide_group_kill_tests.rs::running_not_killed_done_is_not_signalled
- Do not signal the group while waiting when the leader is running and a signal was already sent — src/run/decide_group_kill_tests.rs::running_already_killed_waiting_is_not_signalled
- Do not signal the group at the limit when the leader is running and a signal was already sent — src/run/decide_group_kill_tests.rs::running_already_killed_at_the_limit_is_not_signalled_again
- Do not signal the group on completion when the leader is running and a signal was already sent — src/run/decide_group_kill_tests.rs::running_already_killed_done_is_not_signalled
- Signal the group while waiting when the leader is exited but unreaped and no signal has been sent — src/run/decide_group_kill_tests.rs::exited_unreaped_not_killed_waiting_is_signalled
- Signal the group at the limit when the leader is exited but unreaped and no signal has been sent — src/run/decide_group_kill_tests.rs::exited_unreaped_not_killed_at_the_limit_is_signalled
- Signal the group on completion when the leader is exited but unreaped and no signal has been sent — src/run/decide_group_kill_tests.rs::exited_unreaped_not_killed_done_is_signalled
- Do not signal the group while waiting when the leader is exited but unreaped and a signal was already sent — src/run/decide_group_kill_tests.rs::exited_unreaped_already_killed_waiting_is_not_signalled
- Do not signal the group at the limit when the leader is exited but unreaped and a signal was already sent — src/run/decide_group_kill_tests.rs::exited_unreaped_already_killed_at_the_limit_is_not_signalled
- Do not signal the group on completion when the leader is exited but unreaped and a signal was already sent — src/run/decide_group_kill_tests.rs::exited_unreaped_already_killed_done_is_not_signalled
- Do not signal the group while waiting when the leader is reaped and no signal has been sent — src/run/decide_group_kill_tests.rs::reaped_not_killed_waiting_is_not_signalled
- Do not signal the group at the limit when the leader is reaped and no signal has been sent — src/run/decide_group_kill_tests.rs::reaped_not_killed_at_the_limit_is_not_signalled
- Do not signal the group on completion when the leader is reaped and no signal has been sent — src/run/decide_group_kill_tests.rs::reaped_not_killed_done_is_not_signalled
- Do not signal the group while waiting when the leader is reaped and a signal was already sent — src/run/decide_group_kill_tests.rs::reaped_already_killed_waiting_is_not_signalled
- Do not signal the group at the limit when the leader is reaped and a signal was already sent — src/run/decide_group_kill_tests.rs::reaped_already_killed_at_the_limit_is_not_signalled
- Do not signal the group on completion when the leader is reaped and a signal was already sent — src/run/decide_group_kill_tests.rs::reaped_already_killed_done_is_not_signalled
- Job is ended once when the leader is gone or at the limit — src/run/decide_job_end_tests.rs::job_is_ended_once_when_the_leader_is_gone_or_at_the_limit
- PID zero is refused — src/run/group_kill_target_tests.rs::pid_zero_is_refused
- PID one is refused — src/run/group_kill_target_tests.rs::pid_one_is_refused
- PID two is the first group signalled — src/run/group_kill_target_tests.rs::pid_two_is_the_first_group_signalled
- An ordinary PID is negated — src/run/group_kill_target_tests.rs::an_ordinary_pid_is_negated
- i32::MAX is negated — src/run/group_kill_target_tests.rs::i32_max_is_negated
- One past i32::MAX is refused — src/run/group_kill_target_tests.rs::one_past_i32_max_is_refused
- u32::MAX is refused — src/run/group_kill_target_tests.rs::u32_max_is_refused
- Return the captured stderr bytes — src/run/kept_bytes_tests.rs::returns_the_contents
- Keep the captured bytes independent of subsequent writes — src/run/kept_bytes_tests.rs::the_copy_does_not_follow_later_changes
- A poisoned lock still gives its bytes — src/run/kept_bytes_tests.rs::a_poisoned_lock_still_gives_its_bytes
- Linux peeks by PID with WEXITED, WNOHANG and its WNOWAIT flag — src/run/peek_exit_call_tests.rs::linux_peeks_by_pid_with_wexited_wnohang_and_its_wnowait
- macOS peeks by PID with WEXITED, WNOHANG and its WNOWAIT flag — src/run/peek_exit_call_tests.rs::macos_peeks_by_pid_with_wexited_wnohang_and_its_wnowait
- FreeBSD has no peek — src/run/peek_exit_call_tests.rs::freebsd_has_no_peek
- Windows has no peek — src/run/peek_exit_call_tests.rs::windows_has_no_peek
- An empty OS name has no peek — src/run/peek_exit_call_tests.rs::an_empty_os_name_has_no_peek
- Keep all ten stderr bytes — src/run/read_capped_tests.rs::ten_bytes_are_all_kept
- Keep only the first 4096 of 5000 stderr bytes — src/run/read_capped_tests.rs::five_thousand_bytes_keep_the_first_4096
- Bytes already kept leave room for 96 more — src/run/read_capped_tests.rs::bytes_already_kept_leave_room_for_96_more
- An empty reader keeps nothing — src/run/read_capped_tests.rs::an_empty_reader_keeps_nothing
- An interrupted read is retried — src/run/read_capped_tests.rs::an_interrupted_read_is_retried
- Another read error is returned — src/run/read_capped_tests.rs::another_read_error_is_returned
- End a timed-out program's grandchildren with its process group — tests/run_grandchildren.rs::run_ends_a_timed_out_programs_grandchildren
- End a timed-out program's grandchildren with its job object on Windows — tests/run_grandchildren.rs::run_ends_a_timed_out_programs_grandchildren_on_windows

## realpath_forgiving

- Resolve the existing prefix through a link and retain the missing tail — tests/contract.rs::file_system::realpath_forgiving_follows_a_link_and_keeps_a_missing_tail

## Conditions that no test checks

- append_line: Write the line and newline together; report WriteZero for a short write: the together-write is proven under append_line, and a short write is an error path no spec names that the real file system cannot be made to give
- append_line: Sync the file and on Unix its parent folder, using dot for an empty parent: a sync leaves nothing a wuji-system test can observe; SPEC-api gives the syncs to oplog-files' own test
- free_bytes: Give a fallback reason when the macOS query supplies no error or no readable error description: the fallback wording is a default no spec names; the no-error case is src/space/volume_available_capacity_tests.rs::description_of_no_error_is_the_fallback_alone
- clone_tree: Clone or copy a regular file named directly as build output: no spec names a file as a build dir
- clone_tree: Keep an existing link at the destination leaf without following it: SPEC-api clone_tree names a symlink at the dir in the folder Kept; no test makes one yet
- clone_tree: Refuse failure to create a missing destination root naming the holder: an error path no spec names; holder-naming refusals for obstacles are proven under clone_tree
- clone_tree: Refuse a newly made ancestor that disappears or becomes a link before opening: a race between create and open that wuji-system cannot force; symlinked ancestors are proven under clone_tree
- clone_tree: Report both errors when cleanup of a failed Windows copy also fails: an error path no spec names, Windows only
- measure_tree: ignore an entry, link target or listing that vanishes mid-walk and keep walking: the real file system cannot lose an entry on cue (SPEC-api), and the stand-in test does not run measure_tree.rs
- free_bytes: on macOS use the volume's available capacity for important usage: a throwaway volume cannot be made to show purgeable space, and the lower bound also holds for the statvfs figure
- free_bytes: on Windows report caller bytes rather than total free: without a quota the two are equal, so no test can tell them apart
