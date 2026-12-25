#[allow(clippy::module_inception)]
mod bisect;
mod bisect_verdict;
mod culprit_of_landing;
mod culprit_resolution;
mod decide_bisect_range;
mod on_first_parent_line;
mod probe_commit;
mod probe_outcome_of;
mod resolution_of_landing;
mod search_first_failing;

#[cfg(test)]
mod culprit_of_landing_tests;
#[cfg(test)]
mod decide_bisect_range_tests;
#[cfg(test)]
mod on_first_parent_line_tests;
#[cfg(test)]
mod probe_outcome_of_tests;
#[cfg(test)]
mod resolution_of_landing_tests;
#[cfg(test)]
mod search_first_failing_tests;

pub use bisect::bisect;
pub(crate) use bisect_verdict::BisectVerdict;
pub(crate) use culprit_of_landing::culprit_of_landing;
pub use culprit_resolution::culprit_resolution;
pub(crate) use decide_bisect_range::decide_bisect_range;
pub(crate) use on_first_parent_line::on_first_parent_line;
pub(crate) use probe_outcome_of::probe_outcome_of;
pub(crate) use resolution_of_landing::resolution_of_landing;
pub(crate) use search_first_failing::search_first_failing;
