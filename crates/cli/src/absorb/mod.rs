//! `ccwuji absorb`: the paths it may fold, its refusals before anything is taken, its reports and its runner.

mod absorb_join_refusal;
mod absorb_paths;
mod absorb_refusal;
mod absorb_report;
mod nothing_to_absorb_report;
mod run_absorb;
mod short_id;

#[cfg(test)]
mod absorb_join_refusal_tests;
#[cfg(test)]
mod absorb_paths_tests;
#[cfg(test)]
mod absorb_refusal_tests;
#[cfg(test)]
mod absorb_report_tests;
#[cfg(test)]
mod nothing_to_absorb_report_tests;
#[cfg(test)]
mod short_id_tests;

use absorb_join_refusal::absorb_join_refusal;
use absorb_paths::absorb_paths;
use absorb_refusal::absorb_refusal;
use absorb_report::absorb_report;
use nothing_to_absorb_report::nothing_to_absorb_report;
pub(crate) use run_absorb::run_absorb;
use short_id::short_id;
