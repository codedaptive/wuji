# snapshot conditions

## snapshot_folder

- Write when no previous snapshot exists — src/decide_snapshot_tests.rs::no_previous_snapshot_writes
- Return the previous commit for an equal tree — src/decide_snapshot_tests.rs::same_tree_as_previous_is_unchanged_with_its_commit
- Write for a different tree — src/decide_snapshot_tests.rs::different_tree_from_previous_writes
- Use HEAD alone for the first parent list — src/snapshot_parents_tests.rs::first_snapshot_has_head_alone
- Put HEAD before the previous snapshot on later writes — src/snapshot_parents_tests.rs::later_snapshot_has_head_then_previous
- Order Wuji-Request before Wuji-Zone — src/snapshot_trailers_tests.rs::request_then_zone
- Give a checkout's snapshot no trailers — src/snapshot_trailers_tests.rs::checkout_has_no_trailers
- Attribute the op to a request target's actor — src/target_actor_tests.rs::target_actor_is_the_actor_of_either_variant[request]
- Attribute the op to a checkout target's actor — src/target_actor_tests.rs::target_actor_is_the_actor_of_either_variant[checkout]
- Expect an absent ref on creation and key the snapshot op by ref and op ID — src/snapshot_op_tests.rs::first_snapshot_moves_a_ref_that_must_not_exist
- Expect the previous commit when updating the snapshot ref — src/snapshot_op_tests.rs::later_snapshot_moves_the_ref_from_the_previous_commit
- Return the written commit, tree and refused files on Done — src/snapshot_from_apply_tests.rs::done_is_the_commit_and_tree_written_with_the_refused_files
- Return OpRepeated with the earlier done record — src/snapshot_from_apply_tests.rs::repeated_is_op_repeated_with_the_earlier_done_record
- Return RefMoved with the failed record — src/snapshot_from_apply_tests.rs::failed_is_ref_moved_with_the_failed_record
- Capture tracked edits and untracked additions in the returned commit tree — tests/snapshot/lifecycle.rs::first_snapshot_saves_tree_parent_trailers_ref_and_attributed_op
- An unchanged repeat adds no snapshot commit or log entry and leaves the ref alone — tests/snapshot/lifecycle.rs::unchanged_folder_writes_nothing_and_a_changed_one_chains_head_and_previous
- Use snapshot as subject with the target request and zone trailers — tests/snapshot/lifecycle.rs::first_snapshot_saves_tree_parent_trailers_ref_and_attributed_op
- Move only the snapshot ref, not HEAD, recording matching attributed Intent and Done entries — tests/snapshot/lifecycle.rs::first_snapshot_saves_tree_parent_trailers_ref_and_attributed_op
- Advance from the previous snapshot with a logged move when content changes — tests/snapshot/lifecycle.rs::unchanged_folder_writes_nothing_and_a_changed_one_chains_head_and_previous
- An attempt starts its own chain without borrowing the request snapshot — tests/snapshot/attempts.rs::attempts_have_independent_snapshot_chains_and_saved_reads_only_the_selected_ref
- Write a checkout's snapshot at refs/wuji/checkout-snap/<branch name> with no trailer, and write nothing when the tree repeats — tests/snapshot/checkout_target.rs::checkout_snapshot_writes_its_own_ref_and_repeats_without_an_op
- Repeat an attempt without logging and extend it only from its own previous commit — tests/snapshot/attempts.rs::attempts_have_independent_snapshot_chains_and_saved_reads_only_the_selected_ref
- Keep request and attempt refs independent when either advances — tests/snapshot/attempts.rs::attempts_have_independent_snapshot_chains_and_saved_reads_only_the_selected_ref
- Reject attempt zero before ref, log or worktree changes — tests/snapshot/saved_state_cases.rs::attempt_zero_is_bad_target_for_snapshot_and_saved_state_before_any_ref_log_or_file_write
- Take unstaged bytes over staged bytes without altering the sparse index or files — tests/snapshot/sparse_excludes.rs::sparse_snapshot_keeps_the_out_of_cone_tree_and_preserves_the_staged_index_and_all_files
- Keep absent out-of-cone HEAD content and publish the ref — tests/snapshot/sparse_excludes.rs::sparse_snapshot_keeps_the_out_of_cone_tree_and_preserves_the_staged_index_and_all_files
- Leave built-in and caller folders out of the tree and keep same-named files — tests/snapshot/forms_excludes.rs::snapshot_folder_excludes_folder_names_and_exact_refused_paths_without_touching_the_index
- Leave build output and caller folders out of the tree and save similarly named paths — tests/snapshot/sparse_excludes.rs::build_outputs_and_caller_excludes_stay_out_but_similar_names_are_saved
- Keep other files with the same basename as a refused path — tests/snapshot/forms_excludes.rs::snapshot_folder_excludes_folder_names_and_exact_refused_paths_without_touching_the_index
- Retain merged out-of-cone content after a clean merge — tests/snapshot/sparse_excludes.rs::snapshot_after_a_merge_keeps_out_of_cone_paths_at_the_merge[false]
- Retain out-of-cone resolutions after a conflicted merge — tests/snapshot/sparse_excludes.rs::snapshot_after_a_merge_keeps_out_of_cone_paths_at_the_merge[true]
- Always exclude target, node_modules and .build as folders — src/folder_excludes_tests.rs::folder_excludes_lists_built_ins_then_folders_then_refused_paths[nothing extra]
- Append caller folders in order including multipart names — src/folder_excludes_tests.rs::folder_excludes_lists_built_ins_then_folders_then_refused_paths[folders in order after the built-ins]
- Skip duplicate built-in and extra names — src/folder_excludes_tests.rs::folder_excludes_lists_built_ins_then_folders_then_refused_paths[a name already listed is skipped]
- Append refusals as literal paths in order — src/folder_excludes_tests.rs::folder_excludes_lists_built_ins_then_folders_then_refused_paths[refused files as exact paths after the folders, in order]
- Use slash separators for nested refused paths — src/folder_excludes_tests.rs::folder_excludes_lists_built_ins_then_folders_then_refused_paths[a nested refused path has '/' separators]
- Return PathNotUtf8 naming the unrepresentable refused path — src/folder_excludes_tests.rs::folder_excludes_lists_built_ins_then_folders_then_refused_paths[a refused path not UTF-8 is named]
- Measure non-directory entries by their own length — src/candidate_size_tests.rs::a_file_or_symlink_gives_its_length
- Skip directories when sizing — src/candidate_size_tests.rs::a_directory_gives_none
- Skip missing entries — src/candidate_size_tests.rs::a_path_not_found_gives_none
- Skip entries beneath a file — src/candidate_size_tests.rs::a_path_under_a_file_gives_none
- Propagate other metadata errors — src/candidate_size_tests.rs::any_other_error_passes_through
- Treat all sized entries as new for the initial cap check — src/cap_candidates_tests.rs::without_head_paths_every_candidate_is_not_in_head
- Exempt only exact HEAD paths on the second check — src/cap_candidates_tests.rs::with_head_paths_exactly_the_held_paths_are_in_head
- Preserve the order of sized entries — src/cap_candidates_tests.rs::the_sized_order_is_kept
- Report path, size and cap one byte above the caller limit — src/cap_refusals_tests.rs::a_new_file_over_the_cap_is_refused_with_its_size_and_the_cap
- Keep a new file exactly at the limit — src/cap_refusals_tests.rs::a_new_file_of_exactly_the_cap_is_kept
- Keep a new file below the limit — src/cap_refusals_tests.rs::a_new_file_under_the_cap_is_kept
- Keep an oversized file present in HEAD — src/cap_refusals_tests.rs::a_file_in_head_over_the_cap_is_kept
- List only refusals in input order — src/cap_refusals_tests.rs::only_the_refused_are_listed_in_input_order
- No candidates yield no refusals — src/cap_refusals_tests.rs::no_candidates_gives_no_refusals
- Reject 5,242,881 bytes at the default cap — src/cap_refusals_tests.rs::the_default_cap_refuses_a_new_file_of_5_242_881_bytes
- Keep 5,242,880 bytes at the default cap — src/cap_refusals_tests.rs::the_default_cap_keeps_a_new_file_of_5_242_880_bytes
- Accept exact agreement between dropped and refused paths regardless of order — src/cap_mismatch_tests.rs::dropped_exactly_the_refused_paths_gives_none
- Identify a refused path still present — src/cap_mismatch_tests.rs::a_refused_path_not_dropped_is_returned
- Identify an unexpected extra drop — src/cap_mismatch_tests.rs::a_dropped_path_that_was_not_refused_is_returned
- List missing drops before unexpected drops in their respective orders — src/cap_mismatch_tests.rs::refused_paths_missing_come_before_extra_dropped_paths
- Exclude a new 6 MiB file but save a changed tracked file of that size — tests/snapshot/caps.rs::new_file_over_the_cap_is_reported_but_a_large_changed_head_file_is_kept
- Still report refusals when the capped tree reuses the previous commit — tests/snapshot/caps.rs::refused_only_change_is_saved_and_the_unchanged_outcome_still_reports_the_refusal
- Do not interpret glob characters in a refused name — tests/snapshot/caps.rs::caller_cap_is_inclusive_and_a_refused_name_with_glob_characters_excludes_only_that_path
- Drop a previously captured new file once it grows beyond the cap — tests/snapshot/caps.rs::new_file_that_grows_or_is_renamed_over_the_cap_drops_from_the_next_snapshot
- After an oversized new file is renamed, list the new name without rewriting the same capped tree — tests/snapshot/caps.rs::new_file_that_grows_or_is_renamed_over_the_cap_drops_from_the_next_snapshot
- A metadata loop leaves history and index untouched and permits retry — tests/snapshot/sizing_edges.rs::a_symlink_loop_over_a_changed_path_is_a_file_size_error_before_commit_ref_or_log_and_retry_keeps_the_work
- Return FileSize with the path and underlying metadata failure — tests/snapshot/sizing_edges.rs::a_symlink_loop_over_a_changed_path_is_a_file_size_error_before_commit_ref_or_log_and_retry_keeps_the_work
- Record a deletion without refusal even at zero cap — tests/snapshot/sizing_edges.rs::deleted_changed_path_is_not_a_size_refusal_even_at_zero_cap
- Return UnbornHead naming the folder before writing history — tests/snapshot/sizing_edges.rs::unborn_head_is_named_before_any_snapshot_commit_ref_or_op
- Refuse an oversized file replacing a directory without reviving old children — tests/snapshot/sizing_edges.rs::over_cap_file_replacing_a_head_directory_is_refused_without_resurrecting_old_children
- Keep the captured bytes if a parent becomes a file before sizing — tests/snapshot/sizing_none.rs::candidates_under_a_replaced_parent_or_now_plain_directories_do_not_become_size_refusals[under-file]
- Keep the captured bytes if the candidate becomes a directory before sizing — tests/snapshot/sizing_none.rs::candidates_under_a_replaced_parent_or_now_plain_directories_do_not_become_size_refusals[directory]
- Keep the captured bytes if a file disappears before sizing — tests/snapshot/sizing_race.rs::a_file_that_disappears_before_sizing_keeps_the_bytes_the_tree_captured_and_is_not_refused
- Return CapMismatch naming a path the capped tree holds that the full tree lacked, writing no snapshot ref or op and leaving the index as it was — tests/snapshot/sizing_race.rs::a_file_added_between_the_two_tree_builds_is_a_cap_mismatch_naming_it_and_snapshot_folder_writes_nothing
- Refuse a new file one byte over the default 5 MiB cap — tests/snapshot/caps.rs::default_cap_is_five_mib_and_a_new_file_one_byte_over_it_is_refused
- Accept an empty new file and refuse a nonempty new file at zero cap — tests/snapshot/caps.rs::at_zero_cap_an_empty_new_file_is_kept_and_a_nonempty_one_is_refused
- Take the new HEAD and then the previous snapshot as parents once HEAD has advanced — tests/snapshot/lifecycle.rs::snapshot_after_head_advances_takes_the_new_head_then_the_previous_snapshot
- Write the first snapshot of an untouched folder with HEAD's tree — tests/snapshot/lifecycle.rs::first_snapshot_of_an_untouched_folder_is_written_with_the_head_tree
- Keep HEAD content for an existing out-of-cone path modified on disk — tests/snapshot/sparse_excludes.rs::an_existing_out_of_cone_path_edited_on_disk_keeps_its_head_content_in_the_snapshot
- Reject an empty zone before building the tree — tests/snapshot/saved_state_cases.rs::a_zone_or_request_that_is_empty_or_holds_a_slash_is_bad_target_before_any_git_or_runner_call[empty zone]
- Reject a zone holding a slash before building the tree — tests/snapshot/saved_state_cases.rs::a_zone_or_request_that_is_empty_or_holds_a_slash_is_bad_target_before_any_git_or_runner_call[zone with a slash]
- Reject an empty request before building the tree — tests/snapshot/saved_state_cases.rs::a_zone_or_request_that_is_empty_or_holds_a_slash_is_bad_target_before_any_git_or_runner_call[empty request]
- Reject a request holding a slash before building the tree — tests/snapshot/saved_state_cases.rs::a_zone_or_request_that_is_empty_or_holds_a_slash_is_bad_target_before_any_git_or_runner_call[request with a slash]
- Return Git on a failed repository read — tests/snapshot/lifecycle.rs::a_failed_repository_tree_ref_or_commit_step_is_the_git_error_and_writes_no_snapshot[head]
- Return Git on a failed tree build — tests/snapshot/lifecycle.rs::a_failed_repository_tree_ref_or_commit_step_is_the_git_error_and_writes_no_snapshot[snapshot_tree_excluding]
- Return Git on a failed snapshot ref read — tests/snapshot/lifecycle.rs::a_failed_repository_tree_ref_or_commit_step_is_the_git_error_and_writes_no_snapshot[read_ref]
- Return Git on a failed commit write — tests/snapshot/lifecycle.rs::a_failed_repository_tree_ref_or_commit_step_is_the_git_error_and_writes_no_snapshot[commit_tree]
- Return Oplog when applying the snapshot op fails — tests/snapshot/lifecycle.rs::a_failed_snapshot_apply_is_the_oplog_error_and_leaves_the_ref_unmoved

## folder_saved_state

- Return unsaved with the current tree before the first snapshot — tests/snapshot/saved_state_cases.rs::saved_state_tracks_the_snapshot_ref_and_lists_the_refused_new_file_without_moving_ref_or_log
- Return saved for a matching tree — tests/snapshot/saved_state_cases.rs::saved_state_tracks_the_snapshot_ref_and_lists_the_refused_new_file_without_moving_ref_or_log
- Compare the capped tree and report a refused-only change as saved with path, size and cap — tests/snapshot/saved_state_cases.rs::saved_state_tracks_the_snapshot_ref_and_lists_the_refused_new_file_without_moving_ref_or_log
- Report unsaved with the next snapshot tree and refusals when included content changes — tests/snapshot/saved_state_cases.rs::saved_state_tracks_the_snapshot_ref_and_lists_the_refused_new_file_without_moving_ref_or_log
- Leave the ref and log unchanged on every read — tests/snapshot/saved_state_cases.rs::saved_state_tracks_the_snapshot_ref_and_lists_the_refused_new_file_without_moving_ref_or_log
- Reject attempt zero without writes — tests/snapshot/saved_state_cases.rs::attempt_zero_is_bad_target_for_snapshot_and_saved_state_before_any_ref_log_or_file_write
- Compare only the selected request or attempt ref — tests/snapshot/attempts.rs::attempts_have_independent_snapshot_chains_and_saved_reads_only_the_selected_ref
- Apply the same folder and exact cap exclusions before and after snapshotting — tests/snapshot/forms_excludes.rs::folder_saved_state_uses_the_same_excludes_and_reports_refusals_before_and_after_a_snapshot
- Read current contents without rerunning a formatter — tests/snapshot/formatter.rs::a_rewriting_formatter_runs_once_with_literal_argv_in_the_folder_and_the_snapshot_follows
- Compare a sparse worktree without changing files or index — tests/snapshot/sparse_excludes.rs::sparse_snapshot_keeps_the_out_of_cone_tree_and_preserves_the_staged_index_and_all_files
- Changes confined to excluded paths leave the folder saved — tests/snapshot/sparse_excludes.rs::build_outputs_and_caller_excludes_stay_out_but_similar_names_are_saved
- An oversized new file alone leaves the default-cap comparison saved without logging — tests/snapshot/caps.rs::refused_only_change_is_saved_and_the_unchanged_outcome_still_reports_the_refusal
- Use the caller cap when comparing a literal glob-like path — tests/snapshot/caps.rs::caller_cap_is_inclusive_and_a_refused_name_with_glob_characters_excludes_only_that_path
- A rename of a refused file alone leaves the comparison saved — tests/snapshot/caps.rs::new_file_that_grows_or_is_renamed_over_the_cap_drops_from_the_next_snapshot
- Compare deletions at zero cap — tests/snapshot/sizing_edges.rs::deleted_changed_path_is_not_a_size_refusal_even_at_zero_cap
- Return UnbornHead with the folder and no writes — tests/snapshot/sizing_edges.rs::unborn_head_is_named_before_any_snapshot_commit_ref_or_op
- Compare a refused file replacing a folder without restoring children — tests/snapshot/sizing_edges.rs::over_cap_file_replacing_a_head_directory_is_refused_without_resurrecting_old_children
- Reject malformed zone and request fields with BadTarget — tests/snapshot/saved_state_cases.rs::a_zone_or_request_that_is_empty_or_holds_a_slash_is_bad_target_before_any_git_or_runner_call
- Return Git on a failed tree build — tests/snapshot/saved_state_cases.rs::a_failed_tree_or_previous_snapshot_read_is_the_git_error_and_writes_nothing[snapshot_tree_excluding]
- Return Git on a failed previous snapshot ref read — tests/snapshot/saved_state_cases.rs::a_failed_tree_or_previous_snapshot_read_is_the_git_error_and_writes_nothing[read_ref]
- Return Git on a failed previous snapshot commit read — tests/snapshot/saved_state_cases.rs::a_failed_tree_or_previous_snapshot_read_is_the_git_error_and_writes_nothing[commit_info]
- Return FileSize on a metadata failure other than a missing path or non-directory parent — tests/snapshot/sizing_edges.rs::a_symlink_loop_over_a_changed_path_is_a_file_size_error_from_the_saved_state_too
- Return CapMismatch naming a path the capped tree holds that the full tree lacked, writing no ref or op and leaving the index as it was — tests/snapshot/sizing_race.rs::a_file_added_between_the_two_tree_builds_is_a_cap_mismatch_from_the_saved_state_too
- Return PathNotUtf8 for an unrepresentable exclusion — src/folder_excludes_tests.rs::folder_excludes_lists_built_ins_then_folders_then_refused_paths[a refused path not UTF-8 is named]

## snapshot_folder_formatted

- Append paths as separate arguments after configured arguments without the program — src/formatter_argv_tests.rs::args_then_paths_in_order_without_the_program
- Pass only paths when no arguments are configured — src/formatter_argv_tests.rs::no_args_gives_only_the_paths
- Build no argv without a formatter — src/formatter_argv_tests.rs::no_formatter_runs_nothing
- Build no argv without eligible paths — src/formatter_argv_tests.rs::no_paths_runs_nothing
- Order changed files before untracked files — src/formatter_paths_tests.rs::changed_then_untracked_in_order
- Skip deleted paths — src/formatter_paths_tests.rs::a_deleted_path_is_not_passed
- Pass only the new side of a rename — src/formatter_paths_tests.rs::a_rename_passes_only_its_new_side
- Skip build output — src/formatter_paths_tests.rs::a_path_the_snapshot_excludes_is_not_passed
- Skip caller exclusions and size refusals — src/formatter_paths_tests.rs::caller_excluded_and_refused_paths_are_not_passed
- Never pass conflicted paths — src/formatter_paths_tests.rs::a_conflicted_path_is_not_passed
- Pass duplicates once at first occurrence — src/formatter_paths_tests.rs::a_path_listed_twice_is_passed_once_in_its_first_place
- Pass nothing for empty status — src/formatter_paths_tests.rs::an_empty_status_passes_nothing
- Map zero exit to Formatted without stderr — src/decide_formatter_result_tests.rs::exit_zero_is_formatted_and_drops_stderr
- Keep code and stderr for nonzero exit — src/decide_formatter_result_tests.rs::a_non_zero_exit_is_failed_with_its_code_and_stderr
- Report signal death as Failed without a code — src/decide_formatter_result_tests.rs::killed_by_a_signal_is_failed_with_no_code
- Retain the spawn error text — src/decide_formatter_result_tests.rs::a_spawn_error_is_spawn_failed_with_its_text
- Keep timeout limit and stderr — src/decide_formatter_result_tests.rs::a_timed_out_run_is_timed_out_with_its_limit_and_stderr
- Keep empty stderr on timeout — src/decide_formatter_result_tests.rs::a_timed_out_run_with_no_stderr_is_timed_out_with_empty_stderr
- Run once in the folder with literal arguments including spaces and leading dashes — tests/snapshot/formatter.rs::a_rewriting_formatter_runs_once_with_literal_argv_in_the_folder_and_the_snapshot_follows
- Save unformatted bytes despite a nonzero exit and list the failure — tests/snapshot/formatter.rs::how_the_formatter_ended_is_reported_and_the_snapshot_still_records_the_files[exit one carries code and stderr]
- Save and log despite a missing executable and list its cause — tests/snapshot/formatter.rs::a_formatter_the_runner_cannot_start_is_spawn_failed_and_does_not_prevent_the_snapshot_or_log
- Skip invocation on a clean folder but write the first snapshot — tests/snapshot/formatter.rs::clean_folder_has_no_formatter_invocation_but_the_first_snapshot_is_written
- With no formatter skip status and return no run while saving edits — tests/snapshot/formatter.rs::no_formatter_never_reads_git_status_and_returns_none_while_saving_changed_files
- Return program, configured arguments and selected paths and snapshot the files on disk after the run without changing the index — tests/snapshot/formatter.rs::a_rewriting_formatter_runs_once_with_literal_argv_in_the_folder_and_the_snapshot_follows
- Leave caller-excluded files untouched and outside the formatted tree — tests/snapshot/forms_excludes.rs::snapshot_folder_formatted_formats_changes_but_not_excluded_folder_files
- Report oversized files without rewriting them — tests/snapshot/formatter_paths.rs::formatter_gets_only_regular_saved_changes_not_deleted_refused_excluded_or_replaced_by_folder_paths
- Preserve the failed formatter report on a completed snapshot op — src/snapshot_from_apply_tests.rs::done_carries_a_failed_formatter_run_and_is_still_written
- Reject a bad target before invoking the formatter — tests/snapshot/saved_state_cases.rs::a_zone_or_request_that_is_empty_or_holds_a_slash_is_bad_target_before_any_git_or_runner_call
- Return Git when status fails — tests/snapshot/formatter.rs::a_failed_status_read_is_the_git_error_and_the_formatter_never_runs
- Propagate a tree construction error before formatting — tests/snapshot/formatter.rs::a_failed_tree_build_before_or_after_the_formatter_is_the_git_error_and_writes_no_snapshot[before the formatter]
- Propagate a tree construction error after formatting — tests/snapshot/formatter.rs::a_failed_tree_build_before_or_after_the_formatter_is_the_git_error_and_writes_no_snapshot[after the formatter]
- Reapply the cap to files resized by the formatter — tests/snapshot/formatter.rs::the_cap_is_applied_again_to_a_file_the_formatter_resized
- Report an oversized argv as a spawn failure without batching and still snapshot — tests/snapshot/formatter.rs::an_argument_list_too_long_is_one_spawn_failure_and_the_snapshot_still_goes_ahead
- Return the run and refusals even when the previous snapshot is reused — tests/snapshot/formatter.rs::a_reused_previous_snapshot_still_returns_the_formatter_run_and_the_refusals
- Propagate a snapshot ref read failure after formatting — tests/snapshot/formatter.rs::a_ref_commit_or_op_failure_after_the_formatter_is_propagated_and_the_formatter_still_ran[read_ref]
- Propagate a commit write failure after formatting — tests/snapshot/formatter.rs::a_ref_commit_or_op_failure_after_the_formatter_is_propagated_and_the_formatter_still_ran[commit_tree]
- Propagate an op failure after formatting — tests/snapshot/formatter.rs::a_ref_commit_or_op_failure_after_the_formatter_is_propagated_and_the_formatter_still_ran[apply]

## run_in_group

- Report signal death with no code and with stderr — tests/snapshot/formatter.rs::run_in_group_passes_its_arguments_to_the_runner_and_reports_how_the_command_ended[a signal leaves no code]
- Report a missing program as SpawnFailed with its cause — tests/snapshot/formatter.rs::run_in_group_passes_its_arguments_to_the_runner_and_reports_how_the_command_ended[a missing program]
- Pass the program, literal arguments, folder and limit to the runner as given — tests/snapshot/formatter.rs::run_in_group_passes_its_arguments_to_the_runner_and_reports_how_the_command_ended

## saved_paths

- Order entries by path bytes, including punctuation versus separators — src/saved_list_tests.rs::saved_list_names_each_change_in_path_byte_order
- Classify a newly present file as Added — src/saved_list_tests.rs::saved_list_names_each_change_in_path_byte_order
- Classify a removed file as Deleted — src/saved_list_tests.rs::saved_list_names_each_change_in_path_byte_order
- Classify a changed file as Modified — src/saved_list_tests.rs::saved_list_names_each_change_in_path_byte_order
- Classify a changed gitlink as Modified — src/saved_list_tests.rs::saved_list_names_each_change_in_path_byte_order
- Treat file-to-folder replacement as deletion of the file — src/saved_list_tests.rs::saved_list_names_each_change_in_path_byte_order
- Omit paths with neither a file nor a gitlink on either side — src/saved_list_tests.rs::saved_list_names_each_change_in_path_byte_order
- Report all additions, edits and deletions between real trees in path order — tests/snapshot/save_rule_cases.rs::saved_paths_are_the_ordered_changes_in_the_commit
- Report the new file and deleted child for folder-to-file replacement — tests/snapshot/save_rule_cases.rs::named_folder_replaced_by_file_matches_snapshot_shape
- An unchanged save reports no entries — tests/snapshot/save_rule_cases.rs::unchanged_save_has_no_saved_paths
- Return Git if listing changed paths fails — tests/snapshot/save_rule_cases.rs::saved_paths_is_the_git_error_when_listing_changes_or_reading_a_path_kind_fails[changed_files]
- Return Git if reading the before path kind fails — tests/snapshot/save_rule_cases.rs::saved_paths_is_the_git_error_when_listing_changes_or_reading_a_path_kind_fails[path_kind]
- Return Git if reading the after path kind fails — tests/snapshot/save_rule_cases.rs::saved_paths_is_the_git_error_when_listing_changes_or_reading_a_path_kind_fails[path_kind after]

## save

- Commit a checkout's save with no Wuji trailer and answer change_id None, even when HEAD carries request trailers — tests/snapshot/checkout_target.rs::checkout_save_omits_trailers_even_when_head_has_request_trailers
- Use the one-line sentence as subject with a terminating newline — src/save_message_tests.rs::sentence_becomes_the_subject_line
- Preserve surrounding spaces in the subject — src/save_message_tests.rs::surrounding_spaces_are_kept
- Reject empty input as BadSentence — src/save_message_tests.rs::empty_sentence_is_bad
- Reject whitespace-only input as BadSentence — src/save_message_tests.rs::whitespace_only_sentence_is_bad
- Reject multiline input as BadSentence — src/save_message_tests.rs::newline_in_sentence_is_bad
- Reject carriage returns as BadSentence — src/save_message_tests.rs::carriage_return_in_sentence_is_bad
- Use the current branch and commit — src/save_head_tests.rs::branch_and_commit_are_returned
- Name the folder for an unborn branch — src/save_head_tests.rs::unborn_on_a_branch_is_unborn_head
- Name the folder for a detached commit — src/save_head_tests.rs::detached_is_detached_head
- Prefer UnbornHead when neither branch nor commit exists — src/save_head_tests.rs::no_branch_and_no_commit_is_unborn_head
- Reuse the ID for matching request and zone — src/save_change_id_tests.rs::head_of_this_request_and_zone_reuses_its_change_id
- Name the matching HEAD missing its ID — src/save_change_id_tests.rs::head_of_this_request_and_zone_without_change_id_is_change_id_missing
- Request a fresh ID without trailers — src/save_change_id_tests.rs::zone_tip_without_trailers_draws_a_new_id
- Do not reuse the same request ID across zones — src/save_change_id_tests.rs::same_request_in_another_zone_draws_a_new_id
- Do not reuse a different request ID within the zone — src/save_change_id_tests.rs::another_request_in_the_same_zone_draws_a_new_id
- Do not borrow an ID when both fields differ — src/save_change_id_tests.rs::another_requests_commit_does_not_lend_its_change_id
- Allow another request to lack an ID — src/save_change_id_tests.rs::another_requests_commit_without_change_id_is_not_an_error
- Read no trailers and draw no ID for a checkout — src/save_change_id_for_tests.rs::save_change_id_for_reuses_or_draws_for_a_request_and_answers_none_for_a_checkout[checkout reads no trailers and draws no id]
- Reuse the ID in the message of the request's own commit — src/save_change_id_for_tests.rs::save_change_id_for_reuses_or_draws_for_a_request_and_answers_none_for_a_checkout[request reuses its id]
- Draw the ID from the log when the message has no Wuji trailers — src/save_change_id_for_tests.rs::save_change_id_for_reuses_or_draws_for_a_request_and_answers_none_for_a_checkout[request draws an id]
- Name HEAD when the request's own message lacks its ID — src/save_change_id_for_tests.rs::save_change_id_for_reuses_or_draws_for_a_request_and_answers_none_for_a_checkout[request without its id]
- Order Wuji-Change-Id, Wuji-Request and Wuji-Zone — src/save_trailers_tests.rs::change_id_then_request_then_zone
- Give a checkout's save no trailers — src/save_trailers_tests.rs::checkout_has_no_trailers
- Key the attributed save op by branch and op ID and move from HEAD to the save commit — src/save_op_tests.rs::moves_the_branch_from_head_to_the_save_commit
- Accept a completed branch move — src/save_from_apply_tests.rs::done_is_ok
- Return OpRepeated carrying the earlier done record — src/save_from_apply_tests.rs::repeated_is_op_repeated_with_the_earlier_done_record
- Return BranchMoved carrying the failed record — src/save_from_apply_tests.rs::failed_is_branch_moved_with_the_failed_record
- Set the index to HEAD for equal trees on an unmoved branch — src/save_unchanged_tests.rs::equal_trees_set_the_index_to_heads_tree
- Take the commit path for different trees on an unmoved branch — src/save_unchanged_tests.rs::different_trees_have_a_commit_to_write
- Accept an exact trailer set — src/keeps_save_trailers_tests.rs::keeps_save_trailers_is_true_only_for_exactly_the_wanted_pairs_in_order[exact match]
- Ignore unrelated trailers — src/keeps_save_trailers_tests.rs::keeps_save_trailers_is_true_only_for_exactly_the_wanted_pairs_in_order[a Signed-off-by after]
- Compare trailer keys case-insensitively — src/keeps_save_trailers_tests.rs::keeps_save_trailers_is_true_only_for_exactly_the_wanted_pairs_in_order[lower-case keys, same values]
- Detect removal of all trailers — src/keeps_save_trailers_tests.rs::keeps_save_trailers_is_true_only_for_exactly_the_wanted_pairs_in_order[no pairs]
- Detect a missing zone — src/keeps_save_trailers_tests.rs::keeps_save_trailers_is_true_only_for_exactly_the_wanted_pairs_in_order[Wuji-Zone missing]
- Detect a substituted ID — src/keeps_save_trailers_tests.rs::keeps_save_trailers_is_true_only_for_exactly_the_wanted_pairs_in_order[Wuji-Change-Id with another value]
- Detect duplicate trailer sets — src/keeps_save_trailers_tests.rs::keeps_save_trailers_is_true_only_for_exactly_the_wanted_pairs_in_order[the set repeated twice]
- Detect reordered trailers — src/keeps_save_trailers_tests.rs::keeps_save_trailers_is_true_only_for_exactly_the_wanted_pairs_in_order[order swapped]
- Accept any message when no trailers are wanted — src/keeps_save_trailers_tests.rs::keeps_save_trailers_with_nothing_wanted_is_true
- Keep all changes with no names — src/committed_paths_tests.rs::committed_paths_keeps_only_named_entries_in_saved_order[(&[("src/b", Modified), ("src/a", Added), ("gone", Deleted)], &[], &[("src/b", Modified), ("src/a", Added), ("gone", Deleted)])]
- Select only whole-component descendants — src/committed_paths_tests.rs::committed_paths_keeps_only_named_entries_in_saved_order[(&[("src/a", Added), ("src/b", Modified), ("srcx/f", Deleted)], &["src"], &[("src/a", Added), ("src/b", Modified)])]
- Select an exact file — src/committed_paths_tests.rs::committed_paths_keeps_only_named_entries_in_saved_order[(&[("src/a", Added), ("src/b", Modified), ("other", Deleted)], &["src/b"], &[("src/b", Modified)])]
- Select nothing for unrelated names — src/committed_paths_tests.rs::committed_paths_keeps_only_named_entries_in_saved_order[(&[("srcx/f", Added), ("other", Deleted)], &["src"], &[])]
- Preserve saved order rather than name order — src/committed_paths_tests.rs::committed_paths_keeps_only_named_entries_in_saved_order[(&[("z", Deleted), ("src/a", Modified), ("a", Added)], &["a", "src", "z"], &[("z", Deleted), ("src/a", Modified), ("a", Added)])]
- Keep both sides of a named shape change — src/committed_paths_tests.rs::committed_paths_keeps_only_named_entries_in_saved_order[(&[("p", Deleted), ("p/a", Added), ("q", Modified)], &["p"], &[("p", Deleted), ("p/a", Added)])]
- Select all changes for dot — src/committed_paths_tests.rs::committed_paths_keeps_only_named_entries_in_saved_order[(&[("src/a", Added), ("src/b", Modified), ("srcx/f", Deleted)], &["."], &[("src/a", Added), ("src/b", Modified), ("srcx/f", Deleted)])]
- Select a dot-prefixed folder — src/committed_paths_tests.rs::committed_paths_keeps_only_named_entries_in_saved_order[(&[("src/a", Added), ("src/b", Modified), ("srcx/f", Deleted)], &["./src"], &[("src/a", Added), ("src/b", Modified)])]
- Select a dot-prefixed file — src/committed_paths_tests.rs::committed_paths_keeps_only_named_entries_in_saved_order[(&[("src/a", Added), ("src/b", Modified), ("srcx/f", Deleted)], &["./src/a"], &[("src/a", Added)])]
- Commit on HEAD with the supplied subject and one of each required trailer, leaving clean status — tests/snapshot/forms_save.rs::save_first_commit_has_trailers_once_each_and_clean_status
- Exclude extra folders while keeping similar names — tests/snapshot/forms_save.rs::save_leaves_the_extra_folders_out_of_the_saved_tree
- Draw a fresh 32-letter ID on a zone tip and reuse it on the next request commit — tests/snapshot/save_cases.rs::save_on_zone_tip_draws_a_new_id_leaves_status_clean_and_next_save_reuses_the_requests_id
- On unchanged HEAD initialize only the snapshot, return HEAD without an ID and reset the index — tests/snapshot/save_cases.rs::unchanged_save_keeps_index_at_heads_tree_and_entries_and_repeat_writes_no_history
- Return ChangeIdMissing after the safety snapshot without saving a branch commit — tests/snapshot/save_cases.rs::this_requests_head_without_change_id_refuses_after_snapshot_without_saving_a_branch_commit
- Wrap a malformed HEAD ID as Trailers and preserve branch, index and work — tests/snapshot/save_cases.rs::malformed_change_id_in_head_trailers_is_typed_and_preserves_branch_index_and_work
- Return IndexNotSet naming the logged commit when the index step fails, preserving files and old index — tests/snapshot/save_cases.rs::a_failed_index_step_produces_index_not_set_after_logged_branch_move_without_touching_files_or_old_index
- Record the caller as actor on a completed save move after snapshotting — tests/snapshot/save_cases.rs::save_on_zone_tip_draws_a_new_id_leaves_status_clean_and_next_save_reuses_the_requests_id
- Save tracked edits and new files without staging and set the index to the returned tree — tests/snapshot/save_cases.rs::save_on_zone_tip_draws_a_new_id_leaves_status_clean_and_next_save_reuses_the_requests_id
- Repeat an unchanged save without new commits, branch movement or log entries — tests/snapshot/save_cases.rs::unchanged_save_keeps_index_at_heads_tree_and_entries_and_repeat_writes_no_history
- Reject detached HEAD before snapshotting — tests/snapshot/save_cases.rs::detached_and_unborn_heads_are_named_before_any_snapshot_commit_ref_or_op_is_written[true]
- Reject unborn HEAD before snapshotting — tests/snapshot/save_cases.rs::detached_and_unborn_heads_are_named_before_any_snapshot_commit_ref_or_op_is_written[false]
- Reject an empty subject before history changes — tests/snapshot/save_cases.rs::blank_and_multiline_sentences_refuse_before_snapshot_or_any_history_write[""]
- Reject spaces and tabs alone before history changes — tests/snapshot/save_cases.rs::blank_and_multiline_sentences_refuse_before_snapshot_or_any_history_write[" \t"]
- Reject a lone LF before history changes — tests/snapshot/save_cases.rs::blank_and_multiline_sentences_refuse_before_snapshot_or_any_history_write["\n"]
- Reject embedded LF before history changes — tests/snapshot/save_cases.rs::blank_and_multiline_sentences_refuse_before_snapshot_or_any_history_write["subject\nbody"]
- Reject embedded CR before history changes — tests/snapshot/save_cases.rs::blank_and_multiline_sentences_refuse_before_snapshot_or_any_history_write["subject\rbody"]
- List Added, Deleted and Modified entries in path order — tests/snapshot/save_rule_cases.rs::saved_paths_are_the_ordered_changes_in_the_commit
- Return all outside paths with reasons, keeping the snapshot, branch, index and log intact — tests/snapshot/save_rule_cases.rs::outside_paths_refuse_without_a_save_and_keep_the_snapshot
- Report matching patterns and omit exceptions — tests/snapshot/save_rule_cases.rs::patterns_refuse_with_the_last_matching_pattern_and_keep_exceptions
- Even dot must pass patterns before branch movement — tests/snapshot/save_rule_cases.rs::named_dot_refuses_a_matching_path_without_committing
- Refuse a matching descendant of a named folder — tests/snapshot/save_rule_cases.rs::named_folder_refuses_a_matching_descendant_without_committing
- Allow an exactly named matching file — tests/snapshot/save_rule_cases.rs::exactly_named_matching_file_is_committed
- Allow a clean named folder outside the allowed set — tests/snapshot/save_rule_cases.rs::named_folder_outside_allowed_commits_its_clean_file
- Save deletion of a pattern match — tests/snapshot/save_rule_cases.rs::deleting_a_refused_pattern_is_saved
- Allow a root addition with no allowed roots — tests/snapshot/save_rule_cases.rs::empty_allowed_paths_permit_a_root_file
- Return an empty saved list when unchanged — tests/snapshot/save_rule_cases.rs::unchanged_save_has_no_saved_paths
- Keep a named new out-of-cone file on disk and in the commit and index — tests/snapshot/save_rule_cases.rs::save_named_new_file_outside_cone_is_saved_and_kept
- Commit only the named edit, leaving other edits unstaged and additions untracked — tests/snapshot/save_rule_cases.rs::named_file_commits_only_its_change_and_leaves_other_work_unsaved
- Dot commits the whole snapshot including deletions — tests/snapshot/save_rule_cases.rs::named_dot_commits_the_whole_snapshot
- Commit only descendants of a named folder, not prefix siblings — tests/snapshot/save_rule_cases.rs::named_folder_commits_its_changed_descendants_only
- Neither check nor commit an unnamed pattern match — tests/snapshot/save_rule_cases.rs::unnamed_refused_pattern_does_not_block_or_enter_save
- Neither check nor commit an unnamed outside path — tests/snapshot/save_rule_cases.rs::unnamed_outside_path_does_not_block_or_enter_save
- Commit a named deletion alone — tests/snapshot/save_rule_cases.rs::named_deletion_is_committed_without_other_changes
- With no named change leave HEAD alone, repair the index and snapshot other edits — tests/snapshot/save_rule_cases.rs::unchanged_named_path_leaves_branch_and_repairs_index
- Replace a named file with its new descendants — tests/snapshot/save_rule_cases.rs::named_file_replaced_by_folder_matches_snapshot_shape
- Replace a named folder with a file and report the child deletion — tests/snapshot/save_rule_cases.rs::named_folder_replaced_by_file_matches_snapshot_shape
- Refuse an outside addition in a sparse folder but retain it in the safety snapshot — tests/snapshot/save_rule_cases.rs::sparse_folder_refuses_a_new_file_outside_the_cone_and_keeps_it_in_the_snapshot
- Move only the attempt branch and snapshot, inheriting the request ID without an attempt trailer — tests/snapshot/attempts.rs::attempt_saves_move_only_the_try_branch_and_inherit_the_requests_change_id_without_an_attempt_trailer[1]
- Log the attempt snapshot before the attempt save and repeat without log changes — tests/snapshot/attempts.rs::attempt_saves_move_only_the_try_branch_and_inherit_the_requests_change_id_without_an_attempt_trailer[37]
- Save in-cone changes on the merge parent without losing merged files — tests/snapshot/sparse_excludes.rs::save_after_a_merge_keeps_out_of_cone_paths_at_the_merge[false]
- Keep resolved out-of-cone content and list only the in-cone edit — tests/snapshot/sparse_excludes.rs::save_after_a_merge_keeps_out_of_cone_paths_at_the_merge[true]
- Retry after IndexNotSet to repair index entries without changing files, commits, refs or log — tests/snapshot/save_repair.rs::a_save_after_index_not_set_repairs_the_stale_index_with_no_commit_ref_or_log_movement
- Forward a bad target as Snapshot — tests/snapshot/save_cases.rs::a_target_tree_or_publication_error_of_the_snapshot_step_is_forwarded_as_a_snapshot_error[target]
- Forward a failed tree build as Snapshot — tests/snapshot/save_cases.rs::a_target_tree_or_publication_error_of_the_snapshot_step_is_forwarded_as_a_snapshot_error[tree]
- Forward a failed snapshot publication as Snapshot — tests/snapshot/save_cases.rs::a_target_tree_or_publication_error_of_the_snapshot_step_is_forwarded_as_a_snapshot_error[publication]
- Apply caller cap and return nonempty refusals even for an unchanged save — tests/snapshot/save_cases.rs::an_unchanged_save_applies_the_cap_and_reports_the_refusals
- Keep the full snapshot tree in the result when a named commit differs — tests/snapshot/save_rule_cases.rs::a_named_save_returns_the_snapshot_tree_and_not_the_commit_tree
- Treat a trailing dot component as the same named folder — tests/snapshot/save_rule_cases.rs::a_named_folder_with_a_trailing_dot_is_the_same_folder
- Make no save commit on PathsRefused — tests/snapshot/save_rule_cases.rs::a_refused_save_never_reaches_the_commit_step
- Draw a new change ID when HEAD is this request's commit in another zone — tests/snapshot/save_cases.rs::a_head_of_another_request_or_zone_draws_a_new_change_id[("request-17", "other-zone")]
- Draw a new change ID when HEAD is another request's commit in this zone — tests/snapshot/save_cases.rs::a_head_of_another_request_or_zone_draws_a_new_change_id[("other-request", "snapshot-zone")]
- Wrap a Git error from reading HEAD — tests/snapshot/save_cases.rs::a_git_error_is_the_snapshot_git_error_and_leaves_every_later_step_undone[head]
- Wrap a Git error from the message step — tests/snapshot/save_cases.rs::a_git_error_from_the_message_tree_or_commit_step_is_the_snapshot_git_error_and_moves_no_branch[with_trailers]
- Wrap a Git error from the tree step — tests/snapshot/save_cases.rs::a_git_error_from_the_message_tree_or_commit_step_is_the_snapshot_git_error_and_moves_no_branch[tree_with_paths_answered]
- Wrap a Git error from the commit step — tests/snapshot/save_cases.rs::a_git_error_from_the_message_tree_or_commit_step_is_the_snapshot_git_error_and_moves_no_branch[commit_with_hooks]
- Wrap Oplog on save application failure — tests/snapshot/save_cases.rs::an_oplog_error_at_the_snapshot_or_the_save_move_is_the_snapshot_oplog_error_and_moves_no_branch[true]
- Report IndexNotSet naming HEAD if unchanged index repair fails — tests/snapshot/save_repair.rs::an_unchanged_save_whose_index_step_fails_is_index_not_set_naming_head_and_writes_no_commit

## save_from_snapshot

- For an unchanged capture return built_on without an ID and preserve later files and the snapshot ref — tests/snapshot/save_from_snapshot_cases.rs::an_unchanged_snapshot_leaves_the_branch_at_built_on_and_sets_the_index_to_its_tree
- Return BranchMoved for a changed capture on a moved branch without overwriting foreign work — tests/snapshot/save_from_snapshot_cases.rs::a_moved_branch_refuses_a_changed_snapshot_and_keeps_the_foreign_commit_and_files
- Return BranchMoved even for an equal capture on a moved branch without resetting the index — tests/snapshot/save_from_snapshot_cases.rs::a_moved_branch_refuses_an_unchanged_snapshot_without_resetting_the_index
- Commit the captured tree on built_on without resnapshotting or including later additions — tests/snapshot/forms_save.rs::save_from_snapshot_uses_the_captured_tree_without_a_new_snapshot
- Check against built_on and report PathsRefused before BranchMoved — tests/snapshot/save_rule_cases.rs::refused_snapshot_takes_precedence_over_a_moved_branch
- Commit only the captured selection, set the index to the commit and leave later edits unsaved — tests/snapshot/save_rule_cases.rs::named_file_from_snapshot_commits_only_captured_selection
- Do not repair the index as unchanged when equal trees accompany a moved HEAD — src/save_unchanged_tests.rs::equal_trees_with_head_moved_take_the_commit_path
- Continue to the commit path when HEAD moved and trees differ — src/save_unchanged_tests.rs::different_trees_with_head_moved_take_the_commit_path
- Carry the written commit, ID, saved changes, snapshot tree and cap refusals — src/saved_with_snapshot_from_tests.rs::written_save_carries_its_commit_and_change_id
- Carry empty lists and no ID when nothing was written or refused — src/saved_with_snapshot_from_tests.rs::an_empty_refused_list_passes_through_empty
- Reject a blank or multiline sentence as BadSentence — tests/snapshot/save_from_snapshot_cases.rs::a_blank_or_multiline_sentence_is_bad_sentence_before_any_write
- Reject an unborn HEAD — tests/snapshot/save_from_snapshot_cases.rs::a_detached_or_unborn_head_is_named_before_any_write[false]
- Reject a detached HEAD — tests/snapshot/save_from_snapshot_cases.rs::a_detached_or_unborn_head_is_named_before_any_write[true]
- Use built_on rather than current HEAD for the change ID and trailers — tests/snapshot/save_from_snapshot_cases.rs::the_change_id_comes_from_built_on_and_not_from_the_moved_head[missing]
- Report a built_on of this request that has no change ID — tests/snapshot/save_from_snapshot_cases.rs::the_change_id_comes_from_built_on_and_not_from_the_moved_head[missing]
- Report a malformed built_on change ID — tests/snapshot/save_from_snapshot_cases.rs::the_change_id_comes_from_built_on_and_not_from_the_moved_head[malformed]
- Refuse a captured path that matches a pattern — tests/snapshot/save_from_snapshot_cases.rs::captured_paths_meet_the_refuse_patterns_unless_named_exactly[unnamed]
- Allow a captured path named exactly despite a matching pattern — tests/snapshot/save_from_snapshot_cases.rs::captured_paths_meet_the_refuse_patterns_unless_named_exactly[named exactly]
- Preserve index, snapshot and log and create no commit on path refusal — tests/snapshot/save_from_snapshot_cases.rs::a_refused_captured_path_keeps_the_index_snapshot_and_log_and_makes_no_commit
- Return the full snapshot tree when a named commit differs — tests/snapshot/save_rule_cases.rs::a_named_save_from_snapshot_returns_the_snapshot_tree_and_not_the_commit_tree
- Repair a stale index on unchanged input without writing a save op — tests/snapshot/save_from_snapshot_cases.rs::an_unchanged_capture_repairs_a_stale_index_and_writes_no_save_op
- Log only the branch move on success — tests/snapshot/save_from_snapshot_cases.rs::a_written_save_from_snapshot_logs_only_the_branch_move
- Report a Git error reading built_on — tests/snapshot/save_from_snapshot_cases.rs::a_failed_read_of_built_on_or_write_of_the_commit_is_the_git_error[commit_info]
- Report a Git error writing the commit — tests/snapshot/save_from_snapshot_cases.rs::a_failed_read_of_built_on_or_write_of_the_commit_is_the_git_error[commit_with_hooks]
- Report Oplog when applying the save op fails — tests/snapshot/save_from_snapshot_cases.rs::a_failed_save_apply_is_the_oplog_error_and_moves_no_branch
- Report IndexNotSet for a failed index update — tests/snapshot/save_from_snapshot_cases.rs::a_failed_index_update_is_index_not_set_naming_the_written_commit

## commit_paths

- Use the supplied message and sole parent and return the committed tree — tests/snapshot/commit_paths_cases.rs::commit_paths_added_changed_deleted_and_explicit_excluded_files
- Commit a named new out-of-cone file and keep hidden parent content — tests/snapshot/commit_paths_cases.rs::commit_paths_named_new_file_outside_cone_is_committed_and_kept
- Keep parent bytes for unnamed paths while preserving their staged and unstaged edits — tests/snapshot/commit_paths_cases.rs::commit_paths_preserves_unnamed_worktree_and_index_edits
- Return Same when disk matches parent despite staged changes, leaving the index alone and writing no commit — tests/snapshot/commit_paths_cases.rs::commit_paths_same_leaves_the_staged_index_and_skips_commit
- Move no refs and write no op even when a commit is created — tests/snapshot/commit_paths_cases.rs::commit_paths_moves_no_refs_and_writes_no_oplog_entry
- Return Paths(NotAdded) for a named file not in the tree without creating a commit — tests/snapshot/forms_commit_paths.rs::commit_paths_refuses_a_named_file_not_in_the_tree_without_a_commit
- Add named new files from disk — tests/snapshot/commit_paths_cases.rs::commit_paths_added_changed_deleted_and_explicit_excluded_files
- Take changed named files from disk — tests/snapshot/commit_paths_cases.rs::commit_paths_added_changed_deleted_and_explicit_excluded_files
- Remove named missing entries — tests/snapshot/commit_paths_cases.rs::commit_paths_added_changed_deleted_and_explicit_excluded_files
- Include explicitly named build output — tests/snapshot/commit_paths_cases.rs::commit_paths_added_changed_deleted_and_explicit_excluded_files
- Include named files over the default cap — tests/snapshot/commit_paths_cases.rs::commit_paths_added_changed_deleted_and_explicit_excluded_files
- Leave additions, edits and deletions staged against the unmoved HEAD — tests/snapshot/commit_paths_cases.rs::commit_paths_added_changed_deleted_and_explicit_excluded_files
- Reject an absolute path without writes — tests/snapshot/forms_commit_paths.rs::commit_paths_refuses_outside_paths_before_git[/absolute]
- Reject a parent component without writes — tests/snapshot/forms_commit_paths.rs::commit_paths_refuses_outside_paths_before_git[inside/../x]
- Reject even an in-folder symlink ancestor naming path and link without writes — tests/snapshot/forms_commit_paths.rs::commit_paths_refuses_outside_paths_before_git[link/x]
- Set index blobs for added and changed paths — tests/snapshot/commit_paths_cases.rs::commit_paths_added_changed_deleted_and_explicit_excluded_files
- Keep merged out-of-cone content when committing an in-cone edit — tests/snapshot/sparse_excludes.rs::commit_paths_after_a_merge_keeps_out_of_cone_paths_at_the_merge[false]
- Keep resolved out-of-cone content after a conflicted merge — tests/snapshot/sparse_excludes.rs::commit_paths_after_a_merge_keeps_out_of_cone_paths_at_the_merge[true]
- Validate all paths before any Git call — tests/snapshot/forms_commit_paths.rs::commit_paths_refuses_outside_paths_before_git
- Refuse an absolute or parent-part named path before reading any named path's ancestors — tests/snapshot/forms_commit_paths.rs::commit_paths_refuses_every_named_path_before_reading_any
- Return Ancestor with path and cause when ancestor inspection fails — tests/snapshot/forms_commit_paths.rs::commit_paths_reports_an_unreadable_ancestor
- Do not refuse a path whose ancestor is missing — tests/snapshot/forms_commit_paths.rs::commit_paths_stops_the_symlink_check_at_a_missing_ancestor[an absent ancestor]
- Do not refuse a path whose ancestor answers not found — tests/snapshot/forms_commit_paths.rs::commit_paths_stops_the_symlink_check_at_a_missing_ancestor[a not found answer]
- Use the supplied parent rather than HEAD when different — tests/snapshot/commit_paths_cases.rs::commit_paths_uses_the_supplied_parent_not_head
- Keep base bytes for an existing named out-of-cone path edited on disk — tests/snapshot/sparse_excludes.rs::commit_paths_keeps_the_base_bytes_of_a_named_out_of_cone_path_edited_on_disk
- Return Paths(Paths) carrying a refused tree path list — tests/snapshot/forms_commit_paths.rs::commit_paths_preserves_the_overlapping_paths_refusal
- Propagate other Git failures including commit-hook execution errors — tests/snapshot/forms_commit_paths.rs::commit_paths_git_errors_leave_index_and_refs_unchanged
- Report IndexNotSet naming the written commit without moving refs — tests/snapshot/forms_commit_paths.rs::commit_paths_index_not_set_names_the_written_commit
- Repeat after an unmoved branch to reapply the named index entries — tests/snapshot/forms_commit_paths.rs::commit_paths_repeats_after_a_failed_index_step_to_reapply_the_named_index_entries

## Snapshot::new

- Made with the git, the op log, the file system and the runner it is given — tests/snapshot_ops.rs (snapshot_ops contract run)

## Snapshot::commit_paths

- Refuse an absolute named path, naming it, before anything is read — wuji-api contract::snapshot_ops::absolute_path_is_refused_before_reading
- Refuse a named path with a parent part, naming it, before anything is read — wuji-api contract::snapshot_ops::parent_part_is_refused_before_reading
- Answer Same for no named paths — wuji-api contract::snapshot_ops::no_paths_are_the_same

## Snapshot::save

- Answers as save with the handles it holds — tests/snapshot/ops_save.rs::save_matches_free_function_with_exclusions_cap_and_named_rule

## Snapshot::save_from_snapshot

- Answers as save_from_snapshot with the handles it holds — tests/snapshot/ops_save_from_snapshot.rs::save_from_snapshot_matches_free_function_for_captured_work

## Snapshot::snapshot_folder

- Answers as snapshot_folder with the handles it holds — tests/snapshot/ops_snapshot_folder.rs::snapshot_folder_matches_free_function_with_exclusions_and_cap

## Snapshot::snapshot_folder_formatted

- Answers as snapshot_folder_formatted with the handles it holds — tests/snapshot/ops_snapshot_folder_formatted.rs::snapshot_folder_formatted_matches_free_function_with_runner_and_exclusions

## Snapshot::folder_saved_state

- Answers as folder_saved_state with the handles it holds — tests/snapshot/ops_folder_saved_state.rs::folder_saved_state_matches_free_function_with_exclusions_and_cap

## Snapshot::saved_paths

- Answers as saved_paths with the handles it holds — tests/snapshot/ops_saved_paths.rs::saved_paths_matches_free_function_in_head_to_tree_direction
