//! The oplog lock a verb takes, what a refused lock or op log reports, and running an act under it (waiting up to
//! the caller's bound for a held `folders`), under two in order, or under `land` and the join locks of the zones it
//! moves, after recover. Each helper keeps the records recover closed for the MOOT-aware mode (moot's
//! note_recovered).

mod busy_lock_report;
mod folder_lock_fault;
mod folders_wait_default;
mod lock_name_for;
mod lock_report;
mod locked_act;
mod locked_act_waiting;
mod locked_pair_act;
mod locked_uninit_act;
mod locked_zones_act;
mod oplog_report;
mod scoped_lock_report;

#[cfg(test)]
mod busy_lock_report_tests;
#[cfg(test)]
mod folders_wait_default_tests;
#[cfg(test)]
mod lock_name_for_tests;
#[cfg(test)]
mod lock_report_tests;
#[cfg(test)]
mod oplog_report_tests;
#[cfg(test)]
mod scoped_lock_report_tests;

pub(crate) use busy_lock_report::busy_lock_report;
pub(crate) use folder_lock_fault::folder_lock_fault;
pub(crate) use folders_wait_default::FOLDERS_WAIT_DEFAULT;
pub(crate) use lock_name_for::lock_name_for;
pub(crate) use lock_report::lock_report;
pub(crate) use locked_act::locked_act;
pub(crate) use locked_act_waiting::locked_act_waiting;
pub(crate) use locked_pair_act::locked_pair_act;
pub(crate) use locked_uninit_act::locked_uninit_act;
pub(crate) use locked_zones_act::locked_zones_act;
pub(crate) use oplog_report::oplog_report;
pub(crate) use scoped_lock_report::scoped_lock_report;
