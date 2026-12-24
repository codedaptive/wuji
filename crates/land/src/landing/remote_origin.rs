use crate::landing::PublishError;
use crate::squash::LandRefs;
use wuji_api::GitRemote;
use wuji_types::Oid;

pub(crate) fn remote_origin<G: ?Sized + GitRemote>(git: &G, refs: &LandRefs) -> Result<Option<Oid>, PublishError> {
    let refname = format!("refs/heads/{}", refs.origin_branch);
    let listed = git.ls_remote(&refs.remote, std::slice::from_ref(&refname)).map_err(PublishError::Git)?;
    Ok(listed.into_iter().find(|(_, name)| *name == refname).map(|(oid, _)| oid))
}
