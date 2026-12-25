use crate::landing::PushResult;
use wuji_types::{Oid, PublishError};

pub(crate) fn decide_refused_push(
    remote: Option<&Oid>,
    lease: Option<&Oid>,
    new: &Oid,
    failure: PublishError,
) -> Result<PushResult, PublishError> {
    if remote == Some(new) {
        return Ok(PushResult::Pushed);
    }
    if remote == lease {
        return Err(failure);
    }
    Ok(PushResult::Moved)
}
