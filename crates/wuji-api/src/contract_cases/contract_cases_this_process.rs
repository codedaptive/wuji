#[doc(hidden)]
#[macro_export]
macro_rules! contract_cases_this_process {
    ($factory:ident) => {
        $crate::contract_cases!(@tests this_process, $factory, pid_is_the_same_on_every_call, host_name_is_one_clean_word);
    };
}
