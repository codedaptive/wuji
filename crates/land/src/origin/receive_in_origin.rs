use super::{clear_incoming, receive_branch, OriginPush, Received};
use crate::landing::PublishError;
use wuji_api::{GitRefs, LogOps};
use wuji_types::Oid;

pub(crate) fn receive_in_origin<G: ?Sized + GitRefs, L: ?Sized + LogOps>(
    origin_git: &G,
    origin_log: &L,
    push: &OriginPush<'_>,
    lease: Option<&Oid>,
) -> Result<Received, PublishError> {
    let refname = format!("refs/heads/{}", push.refs.origin_branch);
    let found = origin_git.read_ref(&refname).map_err(PublishError::Git)?;
    let answer = if found.as_ref() == Some(push.new) {
        Received::Landed
    } else if found.as_ref() != lease {
        Received::Moved { found }
    } else {
        return receive_branch(origin_git, origin_log, push, lease, refname);
    };
    clear_incoming(origin_git, origin_log, push.new, push.change_id, push.actor)?;
    Ok(answer)
}
