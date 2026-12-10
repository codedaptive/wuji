//! `ccwuji publish [--no-push] [--catch-up]`: its words, its reports in the cli's own words, the batch's publish and
//! its runner.

mod origin_moved_report;
mod parse_publish_args;
mod publish_batch;
mod publish_report;
mod publish_words;
mod remote_stand_report;
mod run_publish;

#[cfg(test)]
mod origin_moved_report_tests;
#[cfg(test)]
mod parse_publish_args_tests;
#[cfg(test)]
mod publish_report_tests;
#[cfg(test)]
mod remote_stand_report_tests;

use origin_moved_report::origin_moved_report;
pub(crate) use parse_publish_args::parse_publish_args;
pub(crate) use publish_batch::publish_batch;
pub(crate) use publish_report::publish_report;
pub(crate) use publish_words::PublishWords;
pub(crate) use remote_stand_report::remote_stand_report;
pub(crate) use run_publish::run_publish;
