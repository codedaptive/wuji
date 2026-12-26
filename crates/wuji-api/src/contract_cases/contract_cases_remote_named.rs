#[doc(hidden)]
#[macro_export]
macro_rules! contract_cases_remote_named {
    ($factory:ident) => {
        mod remote_named {
            #[test]
            fn push_labelled_refused_moves_no_tracking_ref() {
                $crate::contract::remote::push_labelled_refused_moves_no_tracking_ref(super::$factory);
            }
        }
    };
}
