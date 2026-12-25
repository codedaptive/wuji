#[doc(hidden)]
#[macro_export]
macro_rules! contract_cases_repo_bare {
    ($factory:ident) => {
        $crate::contract_cases!(@tests repo_bare, $factory,
            bare_toplevel_refuses,
        );
    };
}
