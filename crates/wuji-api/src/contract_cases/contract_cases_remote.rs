#[doc(hidden)]
#[macro_export]
macro_rules! contract_cases_remote {
    ($factory:ident) => {
        $crate::contract_cases!(@tests remote, $factory,
            fetch_ref_copies_a_ref, fetch_ref_missing_source, unknown_remote_name_is_unreachable,
            push_labelled_sets_a_ref, push_labelled_up_to_date,
            push_labelled_stale_lease_is_refused,
            push_labelled_atomic_one_refused_refuses_all,
            push_labelled_atomic_same_id_guard_pushes_both,
            push_labelled_atomic_same_id_guard_stale_refuses_all,
            ls_remote_glob_lists_the_refs_under_it,
        );
    };
}
