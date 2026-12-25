use wuji_api::LogOps;
use wuji_types::{ApplyOutcome, RefMove};

use super::ReleaseRun;
use crate::release::plan::{plan_record_values, release_op, RecordFields, RecordStep, ReleaseError, RunEnding};

pub(crate) fn write_record<L: LogOps>(
    log: &L,
    run: &mut ReleaseRun,
    step: RecordStep,
    moves: Vec<RefMove>,
    ending: Option<RunEnding>,
    finishes: Option<String>,
) -> Result<ApplyOutcome, ReleaseError> {
    run.records += 1;
    let op = release_op(&run.op_id, run.records, &run.actor, log.unix_now(), run.version.as_ref(), step, moves);
    let values = plan_record_values(&RecordFields {
        version: run.version.clone(),
        policy_commit: run.policy_commit.clone(),
        remotes: run.remotes.clone(),
        starts: run.starts.iter().map(|start| (start.role.clone(), start.id.clone())).collect(),
        step,
        ending,
        finishes,
    });
    Ok(log.apply_with_values(&op, &values).map_err(ReleaseError::Oplog)?.outcome)
}
