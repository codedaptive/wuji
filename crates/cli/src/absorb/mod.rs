mod absorb_join_refusal;
mod absorb_paths;
mod absorb_refusal;
mod absorb_report;
mod nothing_to_absorb_report;
mod run_absorb;
mod run_checkout_absorb;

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

pub(crate) use absorb_join_refusal::absorb_join_refusal;
use absorb_paths::absorb_paths;
use absorb_refusal::absorb_refusal;
use absorb_report::absorb_report;
use nothing_to_absorb_report::nothing_to_absorb_report;
pub(crate) use run_absorb::run_absorb;
use run_checkout_absorb::run_checkout_absorb;
