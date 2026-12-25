#[doc(hidden)]
#[macro_export]
macro_rules! contract_cases_runner {
    ($factory:ident) => {
        $crate::contract_cases!(@tests runner, $factory,
            exit_code_and_output_come_back, past_its_limit_is_ended_as_a_timeout,
            start_detached_returns_before_the_program_ends,
            run_attached_passes_input_and_returns_the_code,
            #[cfg(unix)] run_attached_returns_the_signal,
        );
    };
}
