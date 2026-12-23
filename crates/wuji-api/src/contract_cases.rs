#[macro_export]
macro_rules! contract_cases {
    (@tests $suite:ident, $factory:ident, $($case:ident $(($hook:ident))?),+ $(,)?) => {
        mod $suite {
            $(
                #[test]
                fn $case() {
                    $crate::contract::$suite::$case(super::$factory $(, super::$hook)?);
                }
            )+
        }
    };
    (op_log_file, $factory:ident, $write_log:ident) => {
        $crate::contract_cases!(@tests op_log_file, $factory,
            no_log_reads_none_and_visits_none, appends_read_back_in_order,
            read_back_is_newest_first_and_stops_on_false,
            append_after_a_torn_tail_starts_its_own_line($write_log),
        );
    };
    (lock_files, $factory:ident) => {
        $crate::contract_cases!(@tests lock_files, $factory,
            publish_makes_the_name_readable, second_publish_is_false_and_keeps_the_text,
            remove_is_true_then_false, read_of_an_absent_name_is_none,
            list_is_sorted_published_names_not_removed,
        );
    };
    (pid_probe, $factory:ident) => {
        $crate::contract_cases!(@tests pid_probe, $factory, own_pid_is_alive_and_agrees_with_pid_state);
    };
    (this_process, $factory:ident) => {
        $crate::contract_cases!(@tests this_process, $factory, pid_is_the_same_on_every_call, host_name_is_one_clean_word);
    };
    (clock, $factory:ident) => {
        $crate::contract_cases!(@tests clock, $factory, unix_nanos_never_goes_back, monotonic_advances_by_at_least_the_sleep);
    };
    (entropy, $factory:ident) => {
        $crate::contract_cases!(@tests entropy, $factory, two_fills_differ);
    };
    (log_ops, $factory:ident, $git:ident, $hold:ident) => {
        $crate::contract_cases!(@tests log_ops, $factory,
            apply_moves_its_refs_and_reads_back_done($git),
            same_key_again_answers_repeated($git),
            stale_old_value_moves_nothing($git),
            values_read_back_with_their_record($git),
            protected_ref_moved_backward_is_refused($git),
            free_lock_runs_the_work_and_is_free_after,
            held_lock_answers_its_holder($hold),
            unknown_op_id_has_no_open_intent,
            two_op_ids_and_two_change_ids_differ,
        );
    };
    (file_system, $factory:ident) => {
        $crate::contract_cases!(@tests file_system, $factory,
            write_whole_then_read_gives_the_bytes_back, read_list_and_entry_of_nothing_answer_none,
            append_line_after_a_torn_tail_starts_its_own_line,
            remove_file_and_remove_tree_answer_true_then_false, rename_moves_a_file,
            a_removed_or_overwritten_link_no_longer_shows, read_follows_a_link_to_a_file,
            list_follows_a_link_to_a_folder, list_of_a_folder_after_its_last_file_goes_is_empty,
            list_is_sorted, entry_tells_a_file_a_folder_and_a_link_apart,
            clone_tree_target_holds_the_source_files, measure_tree_counts_what_was_written,
            measure_tree_counts_a_link_as_its_target_text, measure_tree_newest_is_the_newest_entry,
            realpath_forgiving_follows_a_link_and_keeps_a_missing_tail,
            set_mtime_through_a_link_stamps_the_target,
        );
    };
    (runner, $factory:ident) => {
        $crate::contract_cases!(@tests runner, $factory,
            exit_code_and_output_come_back, past_its_limit_is_ended_as_a_timeout,
        );
    };
    (repo, $factory:ident) => {
        $crate::contract_cases!(@tests repo, $factory,
            toplevel_is_the_repository_folder,
            git_dir_of_the_top_is_the_common_dir,
            hooks_path_setting_unset_is_none,
            config_setting_unset_is_none,
        );
    };
    (refs, $factory:ident) => {
        $crate::contract_cases!(@tests refs, $factory,
            read_ref_gives_the_value, read_ref_absent_is_none,
            read_ref_refuses_a_short_name, list_refs_under_a_prefix,
            list_refs_none_is_empty, rev_parse_names_a_commit,
            rev_parse_unknown_is_none, check_ref_format_valid_is_true,
            check_ref_format_invalid_is_false, update_refs_moves_every_ref,
            update_refs_stale_moves_nothing, update_refs_deletes_a_ref,
            update_refs_labelled_moves_as_update_refs,
        );
    };
    (objects, $factory:ident) => {
        $crate::contract_cases!(@tests objects, $factory,
            write_blob_reads_back_exactly, write_blob_empty_reads_back_empty,
            object_bytes_keeps_order_and_repeats, object_bytes_none_is_empty,
            object_bytes_absent_is_an_error, tree_of_files_reads_back_through_tree_entry,
            tree_of_files_none_is_the_empty_tree, tree_of_files_refuses_a_bad_path,
            commit_info_reads_back_commit_tree, tree_of_a_commit_is_its_tree,
            tree_of_a_tree_is_itself, tree_of_a_blob_is_an_error,
            tree_entry_gives_a_files_blob, tree_entry_absent_is_none,
            tree_entry_refuses_a_folder, tree_entry_kind_answers_file_folder_and_absent,
            tree_entry_typed_folder_is_not_a_blob,
            tree_with_blobs_replaces_contents,
            tree_with_blobs_refuses_a_path_the_base_lacks,
            tree_with_blobs_no_paths_is_the_base_tree,
            tree_with_paths_answered_takes_paths_from_from,
            tree_with_paths_answered_refuses_overlapping_paths,
            trailers_round_trip_through_with_trailers,
            disk_usage_only_no_refs_is_zero, disk_usage_only_refuses_a_short_name,
            disk_usage_only_refuses_a_bad_character, disk_usage_only_unknown_ref_is_an_error,
            disk_usage_only_lone_ref_is_more_than_zero,
        );
    };
    (history, $factory:ident) => {
        $crate::contract_cases!(@tests history, $factory,
            merge_base_of_two_branches, merge_base_of_unrelated_is_none,
            rev_list_is_oldest_first, changed_files_names_differing_paths,
            patch_id_same_change_same_id_on_any_base, patch_id_empty_change_is_none,
            merge_tree_different_paths_is_clean,
            merge_tree_same_change_both_sides_is_clean,
            merge_tree_different_changes_one_path_is_conflicted,
            replay_onto_a_new_base,
            replay_conflicting_is_conflicted,
        );
    };
    (remote, $factory:ident) => {
        $crate::contract_cases!(@tests remote, $factory,
            fetch_ref_copies_a_ref, fetch_ref_missing_source,
            push_labelled_sets_a_ref, push_labelled_up_to_date,
            push_labelled_stale_lease_is_refused,
            push_labelled_atomic_one_refused_refuses_all,
        );
    };
    (folder, $factory:ident, $gone:ident) => {
        $crate::contract_cases!(@tests folder, $factory,
            head_names_the_branch_and_commit,
            status_paths_names_changed_and_untracked,
            set_index_leaves_the_files,
            folder_move_moves_index_and_files,
            folder_move_refuses_over_a_local_edit,
            folder_move_takes_receipts,
            folder_move_takes_identical_untracked,
            write_blob_paths_writes_over_a_local_edit,
            write_blob_paths_no_paths_writes_nothing,
            snapshot_tree_excluding_leaves_out_an_excluded_folder,
            commit_with_hooks_with_no_hooks_commits,
            sparse_set_then_sparse_list, sparse_add_adds_a_path,
            sparse_set_writes_the_covered_files,
            sparse_add_refuses_a_folder_that_is_not_sparse,
            sparse_off_writes_the_whole_tree, sparse_set_keeps_files_inside_a_parent,
            is_sparse_after_set_and_off, sparse_set_refuses_an_empty_path,
            nested_pins_none_is_empty, worktree_add_list_remove,
            worktree_add_leaves_the_folder_empty,
            worktree_fill_writes_the_whole_tree,
            worktree_remove_of_a_gone_folder_drops_its_entry($gone),
            git_dir_of_a_linked_worktree_is_its_admin_dir,
            maintenance_succeeds,
        );
    };
}
