use crate::landing::{push_intent_close, read_push_intent, PushIntentState};
use wuji_api::LogOps;
use wuji_types::{LandRefs, Oid, PublishError};

pub(crate) fn settle_push_intent<L: ?Sized + LogOps>(
    log: &L,
    refs: &LandRefs,
    new: &Oid,
    remote: Option<&Oid>,
    landed: bool,
) -> Result<(), PublishError> {
    let PushIntentState::Open { op_id } = read_push_intent(log, refs, new)? else {
        return Ok(());
    };
    let refname = format!("refs/heads/{}", refs.origin_branch);
    log.close_intent(&op_id, push_intent_close(remote, landed, &refname)).map_err(PublishError::Oplog)?;
    Ok(())
}
