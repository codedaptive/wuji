use wuji_types::Oid;

use super::{ReleaseOutcome, UnfinishedPlan};

pub(crate) fn policy_changed(
    plan: Option<&UnfinishedPlan>,
    policy_at_given: bool,
    commit: &Oid,
    remotes: &[String],
) -> Option<ReleaseOutcome> {
    let plan = plan.filter(|_| !policy_at_given)?;
    if plan.policy_commit == *commit && plan.remotes == remotes {
        return None;
    }
    Some(ReleaseOutcome::PolicyChanged {
        planned_commit: plan.policy_commit.clone(),
        planned_remotes: plan.remotes.clone(),
        commit: commit.clone(),
        remotes: remotes.to_vec(),
    })
}
