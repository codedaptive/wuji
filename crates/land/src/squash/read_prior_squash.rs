use crate::squash::{read_wuji_trailers, PriorSquash};
use wuji_api::{GitHistory, GitObjects, GitRefs};
use wuji_types::{Oid, SquashError};

pub(crate) fn read_prior_squash<G: ?Sized + GitRefs + GitObjects + GitHistory>(
    git: &G,
    squash_ref: &str,
    origin: &Oid,
) -> Result<Option<PriorSquash>, SquashError> {
    let Some(commit) = git.read_ref(squash_ref).map_err(SquashError::Git)? else { return Ok(None) };
    let info = git.commit_info(&commit).map_err(SquashError::Git)?;
    let change_id = read_wuji_trailers(git, &info.message).map_err(SquashError::Trailers)?.change_id;
    let in_origin = git.merge_base(&commit, origin).map_err(SquashError::Git)?.as_ref() == Some(&commit);
    Ok(Some(PriorSquash { commit, info, change_id, in_origin }))
}
