#[doc(hidden)]
#[macro_export]
macro_rules! contract_cases_objects {
    ($factory:ident, $typed:ident) => {
        $crate::contract_cases!(@tests objects, $factory,
            write_blob_reads_back_exactly, write_blob_empty_reads_back_empty,
            object_bytes_keeps_order_and_repeats, object_bytes_none_is_empty,
            object_bytes_absent_is_an_error, tree_of_files_reads_back_through_tree_entry,
            tree_of_files_none_is_the_empty_tree, tree_of_files_refuses_a_bad_path,
            commit_info_reads_back_commit_tree, commit_tree_refuses_a_nul_message, tree_of_a_commit_is_its_tree,
            tree_of_a_tree_is_itself, tree_of_a_blob_is_an_error,
            tree_entry_gives_a_files_blob, tree_entry_absent_is_none,
            tree_entry_refuses_a_folder, tree_entry_kind_answers_file_folder_and_absent,
            tree_entry_typed_folder_is_not_a_blob, tree_entry_typed_under_a_file_is_none,
            tree_entry_typed_gitlink_is_not_a_blob($typed),
            tree_with_blobs_replaces_contents,
            tree_with_blobs_refuses_a_path_the_base_lacks,
            tree_with_blobs_no_paths_is_the_base_tree,
            tree_with_paths_answered_takes_paths_from_from,
            tree_with_paths_answered_refuses_overlapping_paths,
            tree_builders_keep_executable_and_link_entries($typed),
            tree_with_blobs_refuses_repeats_first_then_each_kind($typed),
            trailers_round_trip_through_with_trailers,
            disk_usage_only_no_refs_is_zero, disk_usage_only_refuses_a_short_name,
            disk_usage_only_refuses_a_bad_character, disk_usage_only_unknown_ref_is_an_error,
            disk_usage_only_lone_ref_is_more_than_zero,
        );
    };
}
