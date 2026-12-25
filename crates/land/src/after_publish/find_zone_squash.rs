use crate::after_publish::squash_of_in;
use wuji_api::GitObjects;
use wuji_types::{AfterPublishError, Oid};

pub(crate) fn find_zone_squash<'a, G: ?Sized + GitObjects>(
    git: &G,
    commits: impl IntoIterator<Item = &'a Oid>,
    zone: &str,
    mut accept: impl FnMut(&Oid, &Oid) -> Result<bool, AfterPublishError>,
) -> Result<Option<(Oid, Oid)>, AfterPublishError> {
    let mut squash_of = |commit: &Oid, message: &str| -> Result<Option<(Oid, Oid)>, AfterPublishError> {
        let trailers = git.trailers(message).map_err(AfterPublishError::Git)?;
        let Some(value) = squash_of_in(&trailers, zone) else {
            return Ok(None);
        };
        let source = Oid::parse(value).map_err(AfterPublishError::Git)?;
        Ok(accept(commit, &source)?.then(|| (commit.clone(), source)))
    };
    for commit in commits {
        let info = git.commit_info(commit).map_err(AfterPublishError::Git)?;
        if let Some(found) = squash_of(commit, &info.message)? {
            return Ok(Some(found));
        }
        for parent in info.parents.iter().skip(1) {
            if let Some(found) = squash_of(parent, &git.commit_info(parent).map_err(AfterPublishError::Git)?.message)? {
                return Ok(Some(found));
            }
        }
    }
    Ok(None)
}
