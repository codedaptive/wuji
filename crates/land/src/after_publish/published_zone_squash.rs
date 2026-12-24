use crate::after_publish::{find_zone_squash, read_held, AfterPublishError, SquashOfRead};
use crate::squash::{read_tip, LandRefs};
use wuji_api::{GitHistory, GitObjects, GitRefs};
use wuji_types::Oid;

pub fn published_zone_squash<G: ?Sized + GitRefs + GitObjects + GitHistory>(
    git: &G,
    refs: &LandRefs,
    zone: &str,
) -> Result<Option<Oid>, AfterPublishError> {
    let origin = read_tip(git, &format!("refs/heads/{}", refs.origin_branch)).map_err(AfterPublishError::Squash)?;
    let Some(tip) = git.read_ref(&format!("refs/heads/zone/{zone}")).map_err(AfterPublishError::Git)? else {
        return Ok(None);
    };
    if git.merge_base(&origin, &tip).map_err(AfterPublishError::Git)?.is_none() {
        return Ok(None);
    }
    let commits = git.first_parent_list(&tip, &origin).map_err(AfterPublishError::Git)?;
    let found = find_zone_squash(git, commits.iter(), zone, |_, source| {
        Ok(matches!(read_held(git, zone, source, &tip)?, SquashOfRead::Found { held: Some(_), .. }))
    })?;
    Ok(found.map(|(squash, _)| squash))
}
