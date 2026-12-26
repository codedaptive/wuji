#[doc(hidden)]
#[macro_export]
macro_rules! contract_cases_folder_records {
    ($factory:ident) => {
        $crate::contract_cases!(@tests folder_records, $factory,
            read_checkout_record_answers_the_checkout_record,
            read_recorded_base_answers_the_folder_record,
            rewrite_checkout_base_rewrites_a_checkout_record_only,
            rewrite_request_base_refuses_a_bad_partner_first,
            rewrite_request_base_rewrites_a_request_record_only,
        );
    };
}
