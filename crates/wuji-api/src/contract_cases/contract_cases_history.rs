#[doc(hidden)]
#[macro_export]
macro_rules! contract_cases_history {
    ($factory:ident, $typed:ident) => {
        $crate::contract_cases!(@tests history, $factory,
            merge_base_of_two_branches, merge_base_of_unrelated_is_none,
            rev_list_is_oldest_first, changed_files_names_differing_paths,
            patch_id_same_change_same_id_on_any_base, patch_id_empty_change_is_none,
            changed_files_names_a_mode_only_change($typed),
            patch_id_of_a_mode_only_commit_is_some($typed),
            merge_tree_mode_only_change_is_clean_and_keeps_executable($typed),
            merge_tree_different_paths_is_clean,
            merge_tree_same_change_both_sides_is_clean,
            merge_tree_different_changes_one_path_is_conflicted,
            replay_onto_a_new_base, replay_conflicting_is_conflicted, replay_refuses_a_merge_commit,
        );
    };
}
