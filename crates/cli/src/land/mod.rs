//! `ccwuji land`: its words, its reports in the cli's own words, and its runner. The module shares its name with the
//! land crate, so code here names the crate `::land`.

mod answered_report;
mod land_checked;
mod land_report;
mod land_words;
mod parse_land_args;
mod resolution_refusal_report;
mod run_land;
mod with_repeat_next;
mod with_resolution;

#[cfg(test)]
mod land_report_tests;
#[cfg(test)]
mod parse_land_args_tests;
#[cfg(test)]
mod resolution_refusal_report_tests;
#[cfg(test)]
mod with_repeat_next_tests;
#[cfg(test)]
mod with_resolution_tests;

pub(crate) use land_checked::land_checked;
pub(crate) use land_report::land_report;
pub(crate) use land_words::LandWords;
pub(crate) use parse_land_args::parse_land_args;
pub(crate) use resolution_refusal_report::resolution_refusal_report;
pub(crate) use run_land::run_land;
pub(crate) use with_repeat_next::with_repeat_next;
pub(crate) use with_resolution::with_resolution;
