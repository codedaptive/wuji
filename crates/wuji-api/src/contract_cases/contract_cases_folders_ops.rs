#[doc(hidden)]
#[macro_export]
macro_rules! contract_cases_folders_ops {
    ($factory:ident) => {
        $crate::contract_cases!(@tests folders_ops, $factory,
            drop_attempts_refuses_a_bad_zone_name,
            keep_refuses_a_bad_request_name,
            keep_refuses_attempt_zero,
            widen_refuses_a_path_outside_the_folder,
        );
    };
}
