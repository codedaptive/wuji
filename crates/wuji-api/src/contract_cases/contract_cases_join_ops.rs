#[doc(hidden)]
#[macro_export]
macro_rules! contract_cases_join_ops {
    ($factory:ident, $git:ident) => {
        $crate::contract_cases!(@tests join_ops, $factory,
            replay_mapped_checks_onto_before_tip,
            replay_mapped_by_id_checks_onto_before_tip,
            replay_mapped_refuses_a_missing_tip($git),
            replay_mapped_by_id_refuses_a_missing_tip($git),
            replay_mapped_empty_range_is_clean($git),
            replay_mapped_by_id_empty_range_is_clean($git),
            clean_receipts_are_unchanged,
        );
    };
}
