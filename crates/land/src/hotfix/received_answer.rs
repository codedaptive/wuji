use super::Received;
use crate::landing::{LandError, PublishError};
use oplog::{ApplyOutcome, OplogError};

pub(crate) fn received_answer(
    outcome: Result<ApplyOutcome, OplogError>,
    refname: String,
) -> Result<Received, PublishError> {
    match outcome {
        Ok(ApplyOutcome::Done(_)) => Ok(Received::Landed),
        Ok(ApplyOutcome::Failed(_)) => Ok(Received::Refused {
            refusal: format!("{refname} was not at its expected value in the origin"),
            refname,
        }),
        Err(error @ OplogError::Protected { .. }) => Ok(Received::Refused { refname, refusal: error.to_string() }),
        Ok(ApplyOutcome::Repeated(record)) => Err(PublishError::Land(LandError::OpRepeated(record))),
        Err(error) => Err(PublishError::Land(LandError::Oplog(error))),
    }
}
