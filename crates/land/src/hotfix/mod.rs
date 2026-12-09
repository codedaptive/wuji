//! hotfix: a fix published on its own, one commit on origin's tip with its own evidence, pushed under a remote intent
//! as publish's push is, while a batch in flight stays as it is (publish_hotfix_recorded, which judges the remote
//! against the local origin, and publish_hotfix_checked; SPEC-land 11).

mod apply_hotfix_op;
mod catch_up_origin;
mod decide_hotfix;
mod decide_hotfix_remote;
mod fetched_gap;
mod hotfix_change_id;
mod hotfix_judged;
mod hotfix_op;
mod hotfix_outcome;
mod hotfix_remote;
mod hotfix_run;
mod hotfix_step;
mod integration_follows;
mod judged_remote_step;
mod moved_remote_step;
mod publish_hotfix_checked;
mod publish_hotfix_recorded;
mod publish_hotfix_with;

#[cfg(test)]
mod decide_hotfix_remote_tests;
#[cfg(test)]
mod decide_hotfix_tests;
#[cfg(test)]
mod fetched_gap_tests;
#[cfg(test)]
mod hotfix_op_tests;
#[cfg(test)]
mod integration_follows_tests;

pub use hotfix_judged::HotfixJudged;
pub use hotfix_outcome::HotfixOutcome;
pub use publish_hotfix_checked::publish_hotfix_checked;
pub use publish_hotfix_recorded::publish_hotfix_recorded;

pub(crate) use apply_hotfix_op::apply_hotfix_op;
pub(crate) use catch_up_origin::catch_up_origin;
pub(crate) use decide_hotfix::decide_hotfix;
pub(crate) use decide_hotfix_remote::decide_hotfix_remote;
pub(crate) use fetched_gap::fetched_gap;
pub(crate) use hotfix_change_id::hotfix_change_id;
pub(crate) use hotfix_op::hotfix_op;
pub(crate) use hotfix_remote::HotfixRemote;
pub(crate) use hotfix_run::HotfixRun;
pub(crate) use hotfix_step::HotfixStep;
pub(crate) use integration_follows::integration_follows;
pub(crate) use judged_remote_step::judged_remote_step;
pub(crate) use moved_remote_step::moved_remote_step;
pub(crate) use publish_hotfix_with::publish_hotfix_with;
