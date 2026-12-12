mod guard_file_refusal;
mod parse_promote_args;
mod promote_error_report;
mod promoted_report;
mod run_promote;

#[cfg(test)]
mod guard_file_refusal_tests;
#[cfg(test)]
mod parse_promote_args_tests;
#[cfg(test)]
mod promote_error_report_tests;
#[cfg(test)]
mod promoted_report_tests;

use guard_file_refusal::guard_file_refusal;
use parse_promote_args::parse_promote_args;
use promote_error_report::promote_error_report;
use promoted_report::promoted_report;
pub(crate) use run_promote::run_promote;

const VERB: &str = "promote";
