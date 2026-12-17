//! `ccwuji publish-hotfix <commit> [--no-push] [--catch-up]`: its words, its reports in the cli's own words, and its
//! runner.

mod as_publish_hotfix;
mod hotfix_push_refused_report;
mod hotfix_refusal_report;
mod hotfix_remote_stand_report;
mod parse_publish_hotfix_args;
mod publish_hotfix_args;
mod publish_hotfix_repeat;
mod publish_hotfix_report;
mod run_publish_hotfix;

#[cfg(test)]
mod as_publish_hotfix_tests;
#[cfg(test)]
mod hotfix_push_refused_report_tests;
#[cfg(test)]
mod hotfix_refusal_report_tests;
#[cfg(test)]
mod hotfix_remote_stand_report_tests;
#[cfg(test)]
mod parse_publish_hotfix_args_tests;
#[cfg(test)]
mod publish_hotfix_repeat_tests;
#[cfg(test)]
mod publish_hotfix_report_tests;

pub(crate) use as_publish_hotfix::as_publish_hotfix;
pub(crate) use hotfix_push_refused_report::hotfix_push_refused_report;
pub(crate) use hotfix_refusal_report::hotfix_refusal_report;
pub(crate) use hotfix_remote_stand_report::hotfix_remote_stand_report;
pub(crate) use parse_publish_hotfix_args::parse_publish_hotfix_args;
pub(crate) use publish_hotfix_args::PublishHotfixArgs;
pub(crate) use publish_hotfix_repeat::publish_hotfix_repeat;
pub(crate) use publish_hotfix_report::publish_hotfix_report;
pub(crate) use run_publish_hotfix::run_publish_hotfix;
