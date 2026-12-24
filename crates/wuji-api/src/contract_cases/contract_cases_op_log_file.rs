#[doc(hidden)]
#[macro_export]
macro_rules! contract_cases_op_log_file {
    ($factory:ident, $write_log:ident) => {
        $crate::contract_cases!(@tests op_log_file, $factory,
            no_log_reads_none_and_visits_none, appends_read_back_in_order,
            read_back_is_newest_first_and_stops_on_false,
            append_after_a_torn_tail_starts_its_own_line($write_log),
        );
    };
}
