#[doc(hidden)]
#[macro_export]
macro_rules! contract_cases_runner {
    ($factory:ident) => {
        $crate::contract_cases!(@tests runner, $factory,
            exit_code_and_output_come_back, past_its_limit_is_ended_as_a_timeout,
        );
    };
}
