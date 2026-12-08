//! The oplog lock a verb takes, what a refused lock reports, and running an act under it, or under two
//! in order, after recover.

mod lock_name_for;
mod lock_report;
mod locked_act;
mod locked_pair_act;

#[cfg(test)]
mod lock_name_for_tests;
#[cfg(test)]
mod lock_report_tests;

pub(crate) use lock_name_for::lock_name_for;
pub(crate) use lock_report::lock_report;
pub(crate) use locked_act::locked_act;
pub(crate) use locked_pair_act::locked_pair_act;
