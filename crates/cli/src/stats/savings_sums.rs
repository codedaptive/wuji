//! What sum_savings_log summed from the savings record, before tokens_saved_section reports it.
//! A bare type; savings_sums_tests says which tests exercise it.

use super::RepoSavings;

/// `repositories`: one row per repository in report order (most saved first; ties by name, the unnamed row after the
/// named ones); `total`: their sums, with no repo; `unreadable`: the lines that could not be read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SavingsSums {
    pub repositories: Vec<RepoSavings>,
    pub total: RepoSavings,
    pub unreadable: u64,
}
