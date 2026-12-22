use crate::request_squash::SquashRequestError;
use crate::squash::SquashError;
use gitio::{Git, Oid};
use join::{replay_range_start_with_origin, JoinError};

pub(crate) fn read_request_own_commits(
    git: &Git,
    zone_tip: &Oid,
    origin: &Oid,
    request_ref: &str,
    base: Option<&Oid>,
) -> Result<Vec<(Oid, bool)>, SquashRequestError> {
    let tip = git
        .read_ref(request_ref)
        .map_err(SquashError::Git)?
        .ok_or_else(|| SquashRequestError::Join(JoinError::TipMissing(request_ref.to_string())))?;
    let start = replay_range_start_with_origin(git, zone_tip, Some(origin), &tip, base)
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
