#[allow(clippy::module_inception)]
mod bisect;
mod bisect_answer;
mod bisect_error;
mod bisect_error_display;
mod bisect_error_source;
mod bisect_not_found;
mod bisect_report;
mod bisect_report_display;
mod bisect_verdict;
mod culprit;
mod culprit_error;
mod culprit_error_display;
mod culprit_error_source;
mod culprit_of_landing;
mod culprit_resolution;
mod decide_bisect_range;
mod on_first_parent_line;
mod probe;
mod probe_commit;
mod probe_display;
mod probe_outcome;
mod probe_outcome_of;
mod resolution_of_landing;
mod search_first_failing;
mod test_command;

#[cfg(test)]
mod bisect_error_display_tests;
#[cfg(test)]
mod bisect_error_source_tests;
#[cfg(test)]
mod bisect_report_display_tests;
#[cfg(test)]
mod culprit_error_display_tests;
#[cfg(test)]
mod culprit_error_source_tests;
#[cfg(test)]
mod culprit_of_landing_tests;
#[cfg(test)]
mod decide_bisect_range_tests;
#[cfg(test)]
mod on_first_parent_line_tests;
#[cfg(test)]
mod probe_display_tests;
#[cfg(test)]
mod probe_outcome_of_tests;
#[cfg(test)]
mod resolution_of_landing_tests;
#[cfg(test)]
mod search_first_failing_tests;

pub use bisect::bisect;
pub use bisect_answer::BisectAnswer;
pub use bisect_error::BisectError;
pub use bisect_not_found::BisectNotFound;
pub use bisect_report::BisectReport;
pub(crate) use bisect_verdict::BisectVerdict;
pub use culprit::Culprit;
pub use culprit_error::CulpritError;
pub(crate) use culprit_of_landing::culprit_of_landing;
pub use culprit_resolution::culprit_resolution;
pub(crate) use decide_bisect_range::decide_bisect_range;
pub(crate) use on_first_parent_line::on_first_parent_line;
pub use probe::Probe;
pub use probe_outcome::ProbeOutcome;
pub(crate) use probe_outcome_of::probe_outcome_of;
pub(crate) use resolution_of_landing::resolution_of_landing;
pub(crate) use search_first_failing::search_first_failing;
pub use test_command::TestCommand;
