use crate::request_squash::SquashRequestError;
use crate::squash::SquashError;
use wuji_api::{GitHistory, GitObjects, GitRefs, JoinOps};
use wuji_types::{tip_found, Oid};

pub(crate) fn read_request_own_commits<G: ?Sized + GitRefs + GitHistory + GitObjects, J: ?Sized + JoinOps>(
    git: &G,
    join: &J,
    zone_tip: &Oid,
    origin: &Oid,
    request_ref: &str,
    base: Option<&Oid>,
) -> Result<Vec<(Oid, bool)>, SquashRequestError> {
    let found = git.read_ref(request_ref).map_err(SquashError::Git)?;
    let tip = tip_found(found, request_ref).map_err(SquashRequestError::Join)?;
    let start = join
        .replay_range_start_with_origin(zone_tip, Some(origin), &tip, base)
        .map_err(SquashError::Git)?
        .ok_or_else(|| SquashError::Unrelated { origin: zone_tip.clone(), source: tip.clone() })?;
    git.rev_list(&start, &tip)
        .map_err(SquashError::Git)?
        .into_iter()
        .map(|commit| {
            let info = git.commit_info(&commit).map_err(SquashError::Git)?;
            Ok((commit, info.parents.len() > 1))
        })
        .collect()
}
