//! hotfix: a fix published on its own, one commit on origin's tip with its own evidence, pushed under a remote intent
//! as publish's push is, while a batch in flight stays as it is (publish_hotfix_checked, SPEC-land 11).

mod apply_hotfix_op;
mod catch_up_origin;
mod decide_hotfix;
mod fetched_gap;
mod hotfix_change_id;
mod hotfix_evidence_pushes;
mod hotfix_op;
mod hotfix_outcome;
mod hotfix_run;
mod hotfix_step;
mod integration_follows;
mod publish_hotfix_checked;
mod push_hotfix;
mod read_hotfix_intent;
mod settle_hotfix_intent;

#[cfg(test)]
mod decide_hotfix_tests;
#[cfg(test)]
mod fetched_gap_tests;
#[cfg(test)]
mod hotfix_op_tests;
#[cfg(test)]
mod integration_follows_tests;

pub use hotfix_outcome::HotfixOutcome;
pub use publish_hotfix_checked::publish_hotfix_checked;

pub(crate) use apply_hotfix_op::apply_hotfix_op;
pub(crate) use catch_up_origin::catch_up_origin;
pub(crate) use decide_hotfix::decide_hotfix;
pub(crate) use fetched_gap::fetched_gap;
pub(crate) use hotfix_change_id::hotfix_change_id;
pub(crate) use hotfix_evidence_pushes::hotfix_evidence_pushes;
pub(crate) use hotfix_op::hotfix_op;
pub(crate) use hotfix_run::HotfixRun;
pub(crate) use hotfix_step::HotfixStep;
pub(crate) use integration_follows::integration_follows;
pub(crate) use push_hotfix::push_hotfix;
pub(crate) use read_hotfix_intent::read_hotfix_intent;
pub(crate) use settle_hotfix_intent::settle_hotfix_intent;
