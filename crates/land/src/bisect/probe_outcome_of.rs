use wuji_types::GroupRunEnd;

use super::ProbeOutcome;

pub(crate) fn probe_outcome_of(end: GroupRunEnd) -> Result<ProbeOutcome, String> {
    match end {
        GroupRunEnd::Exited { code: Some(0), .. } => Ok(ProbeOutcome::Passed),
        GroupRunEnd::Exited { code, .. } => Ok(ProbeOutcome::Failed { code }),
        GroupRunEnd::TimedOut { limit, .. } => Ok(ProbeOutcome::TimedOut { limit }),
        GroupRunEnd::SpawnFailed { error } => Err(error),
    }
}
