use crate::replay_start::replay_start;
use gitio::{Git, GitError, Oid};

pub(crate) fn replay_range_start(
    git: &Git,
    zone_tip: &Oid,
    request_tip: &Oid,
    base: Option<&Oid>,
) -> Result<Option<Oid>, GitError> {
    let Some(fork) = git.merge_base(request_tip, zone_tip)? else { return Ok(None) };
    let Some(base) = base else { return Ok(Some(fork)) };
    let in_request = git.is_ancestor(base, request_tip)?;
    let fork_below = in_request && git.is_ancestor(&fork, base)?;
    Ok(Some(replay_start(&fork, Some(base), in_request, fork_below)))
}
