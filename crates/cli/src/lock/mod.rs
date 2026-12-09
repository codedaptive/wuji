//! The oplog lock a verb takes, what a refused lock or op log reports, and running an act under it, or under two
//! in order, after recover.

mod lock_name_for;
mod lock_report;
mod locked_act;
mod locked_pair_act;
mod oplog_report;
mod push_lock_report;
mod scoped_lock_report;
mod unrecorded_move_lock_report;

#[cfg(test)]
mod lock_name_for_tests;
#[cfg(test)]
mod lock_report_tests;
#[cfg(test)]
mod oplog_report_tests;
#[cfg(test)]
mod push_lock_report_tests;
#[cfg(test)]
mod scoped_lock_report_tests;
#[cfg(test)]
mod unrecorded_move_lock_report_tests;

pub(crate) use lock_name_for::lock_name_for;
pub(crate) use lock_report::lock_report;
pub(crate) use locked_act::locked_act;
pub(crate) use locked_pair_act::locked_pair_act;
pub(crate) use oplog_report::oplog_report;
pub(crate) use push_lock_report::push_lock_report;
pub(crate) use scoped_lock_report::scoped_lock_report;
pub(crate) use unrecorded_move_lock_report::unrecorded_move_lock_report;
