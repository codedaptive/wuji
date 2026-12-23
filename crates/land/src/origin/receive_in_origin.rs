use super::{clear_incoming, receive_branch, OriginPush, Received};
use crate::landing::PublishError;
use gitio::{Git, Oid};
use std::path::Path;

pub(crate) fn receive_in_origin(
    push: &OriginPush<'_>,
    origin: &Git,
    common: &Path,
    lease: Option<&Oid>,
) -> Result<Received, PublishError> {
    let refname = format!("refs/heads/{}", push.refs.origin_branch);
    let found = origin.read_ref(&refname).map_err(PublishError::Git)?;
    let answer = if found.as_ref() == Some(push.new) {
        Received::Landed
    } else if found.as_ref() != lease {
        Received::Moved { found }
    } else {
        return receive_branch(push, origin, common, lease, refname);
    };
    clear_incoming(origin, common, push.new, push.change_id, push.actor)?;
    Ok(answer)
}
