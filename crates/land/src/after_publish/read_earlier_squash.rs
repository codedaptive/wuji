use crate::after_publish::read_squash_of;
use wuji_api::{GitHistory, GitObjects};
use wuji_types::{AfterPublishError, Oid};

pub(crate) fn read_earlier_squash<G: ?Sized + GitObjects + GitHistory>(
    git: &G,
    zone: &str,
    squash: &Oid,
    base: &Oid,
) -> Result<Option<(Oid, Oid)>, AfterPublishError> {
    let Some(parent) = git.commit_info(squash).map_err(AfterPublishError::Git)?.parents.into_iter().next() else {
        return Ok(None);
    };
    read_squash_of(git, base, &parent, zone)
}
