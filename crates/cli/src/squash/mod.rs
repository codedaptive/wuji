//! `ccwuji squash`: its words, its reports in the cli's own words, and its runners, for the whole zone and for the
//! part of it named by --fix or --without.

mod parse_squash_args;
mod run_squash;
mod run_squash_part;
mod squash_args;
mod squash_part_refusal_report;
mod squash_part_report;
mod squash_report;

#[cfg(test)]
mod parse_squash_args_tests;
#[cfg(test)]
mod squash_part_refusal_report_tests;
#[cfg(test)]
mod squash_part_report_tests;
#[cfg(test)]
mod squash_report_tests;

pub(crate) use parse_squash_args::parse_squash_args;
pub(crate) use run_squash::run_squash;
pub(crate) use run_squash_part::run_squash_part;
pub(crate) use squash_args::SquashArgs;
pub(crate) use squash_part_refusal_report::squash_part_refusal_report;
pub(crate) use squash_part_report::squash_part_report;
pub(crate) use squash_report::squash_report;
