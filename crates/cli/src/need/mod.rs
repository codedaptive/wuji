//! `ccwuji need <path>...`: the path and branch checks before the lock, the reports of a need, of the paths it
//! refuses and of a need folders refused, the next step added to a finished need, and the runner.

mod need_error_report;
mod need_report;
mod need_with_next;
mod read_need_paths;
mod refused_paths_report;
mod run_need;

#[cfg(test)]
mod need_error_report_tests;
#[cfg(test)]
mod need_report_tests;
#[cfg(test)]
mod need_with_next_tests;
#[cfg(test)]
mod refused_paths_report_tests;

pub(crate) use need_error_report::need_error_report;
pub(crate) use need_report::need_report;
pub(crate) use need_with_next::need_with_next;
pub(crate) use read_need_paths::read_need_paths;
pub(crate) use refused_paths_report::refused_paths_report;
pub(crate) use run_need::run_need;
