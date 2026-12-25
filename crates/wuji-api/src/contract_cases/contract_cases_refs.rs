#[doc(hidden)]
#[macro_export]
macro_rules! contract_cases_refs {
    ($factory:ident) => {
        $crate::contract_cases!(@tests refs, $factory,
            read_ref_gives_the_value, read_ref_absent_is_none,
            read_ref_refuses_a_short_name, list_refs_under_a_prefix,
            list_refs_none_is_empty, rev_parse_names_a_commit,
            rev_parse_unknown_is_none, check_ref_format_valid_is_true,
            check_ref_format_invalid_is_false, update_refs_moves_every_ref,
            update_refs_stale_moves_nothing, update_refs_deletes_a_ref,
            update_refs_labelled_moves_as_update_refs,
            update_refs_labelled_same_id_guard_commits_both,
            update_refs_labelled_same_id_guard_stale_moves_nothing,
            update_refs_labelled_same_id_guard_deleted_moves_nothing,
            update_refs_labelled_no_updates_moves_nothing,
        );
    };
}
