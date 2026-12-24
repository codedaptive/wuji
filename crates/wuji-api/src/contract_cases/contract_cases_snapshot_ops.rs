#[doc(hidden)]
#[macro_export]
macro_rules! contract_cases_snapshot_ops {
    ($factory:ident, $git:ident) => {
        $crate::contract_cases!(@tests snapshot_ops, $factory,
            absolute_path_is_refused_before_reading,
            parent_part_is_refused_before_reading,
            no_paths_are_the_same($git),
        );
    };
}
