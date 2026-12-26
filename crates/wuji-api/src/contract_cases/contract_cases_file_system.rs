#[doc(hidden)]
#[macro_export]
macro_rules! contract_cases_file_system {
    ($factory:ident) => {
        $crate::contract_cases!(@tests file_system, $factory,
            write_whole_then_read_gives_the_bytes_back, read_list_and_entry_of_nothing_answer_none,
            append_line_after_a_torn_tail_starts_its_own_line,
            remove_file_and_remove_tree_answer_true_then_false, rename_moves_a_file,
            a_removed_or_overwritten_link_no_longer_shows, read_follows_a_link_to_a_file,
            list_follows_a_link_to_a_folder, list_of_a_folder_after_its_last_file_goes_is_empty,
            list_is_sorted, entry_tells_a_file_a_folder_and_a_link_apart,
            clone_tree_target_holds_the_source_files, measure_tree_counts_what_was_written,
            measure_tree_counts_a_link_as_its_target_text, measure_tree_newest_is_the_newest_entry,
            measure_tree_names_an_unreadable_entry,
            realpath_forgiving_follows_a_link_and_keeps_a_missing_tail,
            set_mtime_through_a_link_stamps_the_target,
            free_bytes_rejects_a_nul_path,
            rename_moves_a_folder_with_its_contents,
            executable_file_is_runnable,
            missing_folder_and_broken_link_are_not_runnable,
            ordinary_file_runnable_depends_on_platform,
            write_link_makes_a_link_replacing_what_was_there,
            write_new_creates_once_and_keeps_the_first_bytes,
            write_whole_synced_replaces_the_whole_file,
            create_dir_makes_one_new_level, remove_dir_removes_only_an_empty_folder,
            canonicalize_resolves_a_link_and_refuses_a_missing_part,
            remove_tree_of_an_unreadable_folder_keeps_it,
            rename_of_an_unreadable_folder_to_another_parent_is_refused,
            rename_over_an_unreadable_empty_folder_is_refused,
            remove_dir_of_an_unreadable_empty_folder_then_make_it_again,
            making_inside_an_unreadable_folder_is_refused,
            rename_of_an_unreadable_folder_in_its_parent_then_make_it_again,
            rename_out_of_an_unreadable_folder_is_refused,
            clone_tree_of_an_unreadable_source_is_refused,
            clone_tree_of_a_source_under_an_unreadable_parent_is_absent,
        );
    };
}
