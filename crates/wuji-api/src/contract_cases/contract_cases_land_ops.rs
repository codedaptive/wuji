#[doc(hidden)]
#[macro_export]
macro_rules! contract_cases_land_ops {
    ($factory:ident) => {
        $crate::contract_cases!(@tests land_ops, $factory,
            record_evidence_checks_the_name_before_the_detail,
            record_evidence_refuses_a_bad_name,
        );
    };
}
