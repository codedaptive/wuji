use crate::after_publish::{
    find_zone_squash, read_earlier_squash, read_held, read_squash_of, source_behind, SquashOfRead,
};
use wuji_api::{GitHistory, GitObjects, GitRefs};
use wuji_types::{AfterPublishError, Oid};

pub(crate) fn read_publishing<G: ?Sized + GitRefs + GitObjects + GitHistory>(
    git: &G,
    zone: &str,
    origin: &Oid,
    tip: &Oid,
    base: &Oid,
) -> Result<SquashOfRead, AfterPublishError> {
    let Some((squash, source)) = read_squash_of(git, origin, tip, zone)? else {
        return Ok(match base != origin && holds_zone_squash(git, zone, base, tip)? {
            true => SquashOfRead::NotPublishing,
            false => SquashOfRead::Missing,
        });
    };
    let read = read_held(git, zone, &source, tip)?;
    if !matches!(read, SquashOfRead::Found { held: None, .. }) {
        return Ok(read);
    }
    let Some((_, earlier)) = read_earlier_squash(git, zone, &squash, base)? else {
        return Ok(read);
    };
    if !source_behind(git, &source, &earlier)? {
        return Ok(read);
    }
    Ok(SquashOfRead::Superseded { commit: source })
}

fn holds_zone_squash<G: ?Sized + GitObjects + GitHistory>(
    git: &G,
    zone: &str,
    base: &Oid,
    tip: &Oid,
) -> Result<bool, AfterPublishError> {
    let mut next = Some(base.clone());
    while let Some(commit) = next {
        if let Some((squash, _)) = find_zone_squash(git, std::iter::once(&commit), zone, |_, _| Ok(true))? {
            return git.is_ancestor(&squash, tip).map_err(AfterPublishError::Git);
        }
        next = git.commit_info(&commit).map_err(AfterPublishError::Git)?.parents.into_iter().next();
    }
    Ok(false)
}
