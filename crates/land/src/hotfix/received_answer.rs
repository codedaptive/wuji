use super::Received;
use crate::landing::{LandError, PublishError};
use oplog::{ApplyOutcome, OpResult, OplogError};

pub(crate) fn received_answer(
    outcome: Result<ApplyOutcome, OplogError>,
    refname: String,
) -> Result<Received, PublishError> {
    match outcome {
        Ok(ApplyOutcome::Done(_)) => Ok(Received::Landed),
        Ok(ApplyOutcome::Failed(record)) => match record.result {
            Some(OpResult::Stale { actual, .. }) => Ok(Received::Moved { found: actual }),
            _ => Err(PublishError::Land(LandError::OpFailed(record))),
        },
        Err(error @ OplogError::Protected { .. }) => Ok(Received::Refused { refname, refusal: error.to_string() }),
        Err(OplogError::Git(error)) => match hook_refusal(&error.stderr) {
            Some(refusal) => Ok(Received::Refused { refname, refusal }),
            None => Err(PublishError::Land(LandError::Oplog(OplogError::Git(error)))),
        },
        Ok(ApplyOutcome::Repeated(record)) => Err(PublishError::Land(LandError::OpRepeated(record))),
        Err(error) => Err(PublishError::Land(LandError::Oplog(error))),
    }
}

fn hook_refusal(stderr: &str) -> Option<String> {
    let lines = stderr.lines().map(str::trim);
    let fatal = lines.clone().find(|line| {
        line.starts_with("fatal: ref updates aborted by hook")
            || line.starts_with("fatal: in 'prepared' phase, update aborted by the reference-transaction hook")
    })?;
    let reason = lines
        .filter(|line| !line.is_empty() && !line.starts_with("fatal: "))
        .collect::<Vec<_>>()
        .join("\n");
    Some(if reason.is_empty() { fatal.to_owned() } else { reason })
}
