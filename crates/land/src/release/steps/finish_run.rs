use wuji_api::LogOps;

use super::{write_record, ReleaseRun, RunEnd};
use crate::release::plan::{AddReleaseAnswer, PlannedBranch, RecordStep, ReleaseError, ReleasePlan};

pub(crate) fn finish_run<L: LogOps>(
    log: &L,
    mut run: ReleaseRun,
    end: RunEnd,
) -> Result<AddReleaseAnswer, ReleaseError> {
    write_record(log, &mut run, RecordStep::End, Vec::new(), Some(end.ending), end.finishes)?;
    let plan = match (run.version, run.policy_commit, run.starts.is_empty()) {
        (Some(version), Some(policy_commit), false) => Some(ReleasePlan {
            version,
            branches: run
                .roles
                .iter()
                .zip(&run.starts)
                .map(|(role, start)| PlannedBranch {
                    role: role.role.clone(),
                    branch: role.branch.clone(),
                    start: start.id.clone(),
                })
                .collect(),
            policy_commit,
            remotes: run.remotes,
        }),
        _ => None,
    };
    Ok(AddReleaseAnswer {
        op_id: run.op_id,
        plan,
        branches: end.branches,
        stores: run.stores,
        outcome: end.outcome,
        next: end.next,
        notes: run.notes,
        line_whole_at_read: !run.guarded_remote,
    })
}
