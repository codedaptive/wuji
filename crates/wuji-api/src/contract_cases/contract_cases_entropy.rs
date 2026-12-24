#[doc(hidden)]
#[macro_export]
macro_rules! contract_cases_entropy {
    ($factory:ident) => {
        $crate::contract_cases!(@tests entropy, $factory, two_fills_differ);
    };
}
