#[doc(hidden)]
#[macro_export]
macro_rules! contract_cases_repo {
    ($factory:ident) => {
        $crate::contract_cases!(@tests repo, $factory,
            toplevel_is_the_repository_folder,
            git_dir_of_the_top_is_the_common_dir,
            git_dir_of_a_missing_folder_is_no_folder,
            hooks_path_setting_unset_is_none,
            config_setting_unset_is_none,
        );
    };
}
