#[doc(hidden)]
#[macro_export]
macro_rules! contract_cases_lock_files {
    ($factory:ident) => {
        $crate::contract_cases!(@tests lock_files, $factory,
            publish_makes_the_name_readable, second_publish_is_false_and_keeps_the_text,
            remove_is_true_then_false, read_of_an_absent_name_is_none,
            list_is_sorted_published_names_not_removed,
        );
    };
}
