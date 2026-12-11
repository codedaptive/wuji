//! `ccwuji stats`: its words and period, the needs counts and how they are counted, the tokens-saved sums read from
//! the user's savings record, its report, and its runner.

mod count_need_stats;
mod need_stats;
mod read_savings_log;
mod repo_savings;
mod run_stats;
mod savings_sums;
mod since_cutoff;
mod stats_args;
mod stats_report;
mod sum_savings_log;
mod tokens_saved_section;
mod utc_seconds;
mod zone_counts;

#[cfg(test)]
mod count_need_stats_tests;
#[cfg(test)]
mod need_stats_tests;
#[cfg(test)]
mod read_savings_log_tests;
#[cfg(test)]
mod repo_savings_tests;
#[cfg(test)]
mod run_stats_tests;
#[cfg(test)]
mod savings_sums_tests;
#[cfg(test)]
mod since_cutoff_tests;
#[cfg(test)]
mod stats_args_tests;
#[cfg(test)]
mod stats_report_tests;
#[cfg(test)]
mod sum_savings_log_tests;
#[cfg(test)]
mod tokens_saved_section_tests;
#[cfg(test)]
mod utc_seconds_tests;
#[cfg(test)]
mod zone_counts_tests;

pub(crate) use count_need_stats::count_need_stats;
pub(crate) use need_stats::NeedStats;
pub(crate) use read_savings_log::read_savings_log;
pub(crate) use repo_savings::RepoSavings;
pub(crate) use run_stats::run_stats;
pub(crate) use savings_sums::SavingsSums;
pub(crate) use since_cutoff::since_cutoff;
pub(crate) use stats_args::stats_args;
pub(crate) use stats_report::stats_report;
pub(crate) use sum_savings_log::sum_savings_log;
pub(crate) use tokens_saved_section::tokens_saved_section;
pub(crate) use utc_seconds::utc_seconds;
pub(crate) use zone_counts::ZoneCounts;
