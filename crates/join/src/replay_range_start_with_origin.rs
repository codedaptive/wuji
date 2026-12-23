use wuji_api::GitHistory;
use crate::replay_range_start::replay_range_start;
use crate::replay_start_past_origin::replay_start_past_origin;
use wuji_types::{GitError, Oid};

pub fn replay_range_start_with_origin<G: ?Sized + GitHistory>(
    git: &G,
    zone_tip: &Oid,
    origin_tip: Option<&Oid>,
    request_tip: &Oid,
    base: Option<&Oid>,
) -> Result<Option<Oid>, GitError> {
    let Some(start) = replay_range_start(git, zone_tip, request_tip, base)? else { return Ok(None) };
    let Some(origin) = origin_tip else { return Ok(Some(start)) };
    let Some(origin_fork) = git.merge_base(request_tip, origin)? else { return Ok(Some(start)) };
    let below = git.is_ancestor(&start, &origin_fork)?;
    Ok(Some(replay_start_past_origin(&start, &origin_fork, below)))
}
