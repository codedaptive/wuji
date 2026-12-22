#[macro_export]
macro_rules! contract_cases {
    (@tests $suite:ident, $factory:ident, $($case:ident),+ $(,)?) => {
        mod $suite {
            $(
                #[test]
                fn $case() {
                    $crate::contract::$suite::$case(super::$factory);
                }
            )+
        }
    };
    (op_log_file, $factory:ident, $write_log:ident) => {
        mod op_log_file {
            #[test]
            fn no_log_reads_none_and_visits_none() {
                $crate::contract::op_log_file::no_log_reads_none_and_visits_none(super::$factory);
            }
            #[test]
            fn appends_read_back_in_order() {
                $crate::contract::op_log_file::appends_read_back_in_order(super::$factory);
            }
            #[test]
            fn read_back_is_newest_first_and_stops_on_false() {
                $crate::contract::op_log_file::read_back_is_newest_first_and_stops_on_false(super::$factory);
            }
            #[test]
            fn append_after_a_torn_tail_starts_its_own_line() {
                $crate::contract::op_log_file::append_after_a_torn_tail_starts_its_own_line(super::$factory, super::$write_log);
            }
        }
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
            read_ref_gives_the_value,
            read_ref_absent_is_none,
            read_ref_refuses_a_short_name,
            list_refs_under_a_prefix,
            list_refs_none_is_empty,
            rev_parse_names_a_commit,
            rev_parse_unknown_is_none,
            check_ref_format_valid_is_true,
            check_ref_format_invalid_is_false,
            update_refs_moves_every_ref,
            update_refs_stale_moves_nothing,
            update_refs_deletes_a_ref,
            update_refs_labelled_moves_as_update_refs,
        );
    };
    (objects, $factory:ident) => {
        $crate::contract_cases!(@tests objects, $factory,
            write_blob_reads_back_exactly,
            write_blob_empty_reads_back_empty,
            object_bytes_keeps_order_and_repeats,
            object_bytes_none_is_empty,
            object_bytes_absent_is_an_error,
            tree_of_files_reads_back_through_tree_entry,
            tree_of_files_none_is_the_empty_tree,
            tree_of_files_refuses_a_bad_path,
            commit_info_reads_back_commit_tree,
            tree_of_a_commit_is_its_tree,
            tree_of_a_tree_is_itself,
            tree_of_a_blob_is_an_error,
            tree_entry_gives_a_files_blob,
            tree_entry_absent_is_none,
            tree_entry_refuses_a_folder,
            tree_entry_kind_answers_file_folder_and_absent,
            tree_entry_typed_folder_is_not_a_blob,
            tree_with_blobs_replaces_contents,
            tree_with_blobs_refuses_a_path_the_base_lacks,
            tree_with_blobs_no_paths_is_the_base_tree,
            tree_with_paths_answered_takes_paths_from_from,
            tree_with_paths_answered_refuses_overlapping_paths,
            trailers_round_trip_through_with_trailers,
        );
    };
    (history, $factory:ident) => {
        $crate::contract_cases!(@tests history, $factory,
            merge_base_of_two_branches,
            merge_base_of_unrelated_is_none,
            rev_list_is_oldest_first,
            changed_files_names_differing_paths,
            patch_id_same_change_same_id_on_any_base,
            patch_id_empty_change_is_none,
            merge_tree_different_paths_is_clean,
            merge_tree_same_change_both_sides_is_clean,
            merge_tree_different_changes_one_path_is_conflicted,
            replay_onto_a_new_base,
            replay_conflicting_is_conflicted,
        );
    };
    (remote, $factory:ident) => {
        $crate::contract_cases!(@tests remote, $factory,
            fetch_ref_copies_a_ref,
            fetch_ref_missing_source,
            push_labelled_sets_a_ref,
            push_labelled_up_to_date,
            push_labelled_stale_lease_is_refused,
            push_labelled_atomic_one_refused_refuses_all,
        );
    };
    (folder, $factory:ident) => {
        $crate::contract_cases!(@tests folder, $factory,
            head_names_the_branch_and_commit,
            status_paths_names_changed_and_untracked,
            set_index_leaves_the_files,
            folder_move_moves_index_and_files,
            folder_move_refuses_over_a_local_edit,
            write_blob_paths_writes_over_a_local_edit,
            write_blob_paths_no_paths_writes_nothing,
            snapshot_tree_excluding_leaves_out_an_excluded_folder,
            commit_with_hooks_with_no_hooks_commits,
            sparse_set_then_sparse_list,
            sparse_add_adds_a_path,
            is_sparse_after_set_and_off,
            sparse_set_refuses_an_empty_path,
            nested_pins_none_is_empty,
            worktree_add_list_remove,
            maintenance_succeeds,
        );
    };
}
