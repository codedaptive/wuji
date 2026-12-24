#[doc(hidden)]
#[macro_export]
macro_rules! contract_cases_pid_probe {
    ($factory:ident) => {
        $crate::contract_cases!(@tests pid_probe, $factory, own_pid_is_alive_and_agrees_with_pid_state);
    };
}
