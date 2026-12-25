#[doc(hidden)]
#[macro_export]
macro_rules! contract_cases_repo_bare {
    ($factory:ident) => {
        $crate::contract_cases!(@tests repo_bare, $factory,
            bare_linked_toplevel_is_its_own_folder,
            bare_toplevel_refuses,
        );
    };
}
