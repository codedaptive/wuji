#[doc(hidden)]
#[macro_export]
macro_rules! contract_cases_log_ops {
    ($factory:ident, $git:ident, $hold:ident) => {
        $crate::contract_cases!(@tests log_ops, $factory,
            apply_moves_its_refs_and_reads_back_done($git),
            apply_with_no_moves_logs_and_reads_back_done($git),
            same_key_again_answers_repeated($git),
            stale_old_value_moves_nothing($git),
            values_read_back_with_their_record($git),
            protected_ref_moved_backward_is_refused($git),
            free_lock_runs_the_work_and_is_free_after,
            held_lock_answers_its_holder($hold),
            unknown_op_id_has_no_open_intent,
            two_op_ids_and_two_change_ids_differ,
            with_lock_runs_work_and_releases_the_lock,
            with_lock_names_the_holder($hold),
            remote_intent_is_open_then_closed_then_repeated($git),
            host_name_is_not_empty,
        );
    };
}
