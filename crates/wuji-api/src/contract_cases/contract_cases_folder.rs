#[doc(hidden)]
#[macro_export]
macro_rules! contract_cases_folder {
    ($factory:ident, $gone:ident, $link:ident, $unmerge:ident, $ignore:ident, $typed:ident, $place:ident, $runnable:ident, $link_target:ident) => {
        $crate::contract_cases!(@tests folder, $factory,
            head_names_the_branch_and_commit,
            #[cfg(unix)] a_folder_through_a_symlinked_parent_answers_as_its_real_path($link),
            #[cfg(unix)] folder_methods_answer_through_a_symlinked_parent($link),
            status_paths_names_changed_and_untracked, set_index_leaves_the_files,
            #[cfg(unix)] status_paths_sees_mode_and_link_changes($typed, $place),
            #[cfg(unix)] status_paths_reports_a_plain_file_holding_a_link_text_changed($typed, $place),
            #[cfg(windows)] status_paths_on_windows_keeps_the_index_mode($typed),
            folder_move_moves_index_and_files, folder_move_refuses_over_a_local_edit,
            folder_move_takes_receipts, folder_move_takes_identical_untracked,
            write_blob_paths_writes_over_a_local_edit, write_blob_paths_no_paths_writes_nothing,
            snapshot_tree_excluding_leaves_out_an_excluded_folder,
            commit_with_hooks_with_no_hooks_commits,
            sparse_set_then_sparse_list, sparse_add_adds_a_path,
            sparse_set_writes_the_covered_files,
            sparse_add_refuses_a_folder_that_is_not_sparse,
            sparse_off_writes_the_whole_tree, sparse_set_keeps_files_inside_a_parent,
            is_sparse_after_set_and_off, is_sparse_false_when_the_cone_covers_every_path,
            sparse_set_refuses_an_empty_path, sparse_set_refuses_a_tracked_file,
            sparse_set_normalizes_the_paths,
            nested_pins_none_is_empty, worktree_add_list_remove,
            worktree_add_leaves_the_folder_empty, worktree_fill_writes_the_whole_tree,
            worktree_list_marks_a_gone_folder_prunable($gone),
            worktree_remove_of_a_gone_folder_drops_its_entry($gone),
            git_dir_of_a_linked_worktree_is_its_admin_dir, maintenance_succeeds,
            conflicted_index_is_reported_and_refused($unmerge),
            ignored_path_is_left_out_of_status($ignore),
            snapshot_tree_excluding_leaves_out_an_untracked_ignored_path($ignore),
            #[cfg(unix)] snapshot_tree_excluding_keeps_executable_and_link_entries($typed, $place),
            #[cfg(unix)] folder_move_writes_a_mode_only_change($typed, $place, $runnable),
            #[cfg(unix)] write_blob_paths_writes_an_executable_runnable($typed, $runnable),
            #[cfg(unix)] a_link_entry_is_written_to_disk_as_a_link($typed, $link_target),
        );
    };
}
