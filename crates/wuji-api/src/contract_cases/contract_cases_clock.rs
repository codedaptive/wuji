#[doc(hidden)]
#[macro_export]
macro_rules! contract_cases_clock {
    ($factory:ident) => {
        $crate::contract_cases!(@tests clock, $factory, unix_nanos_never_goes_back, monotonic_advances_by_at_least_the_sleep);
    };
}
