//! judge_remote: fetches the remote's origin branch and judges it against the landing's expected origin.
//! No unit test: it fetches from the remote and asks git about ancestry; its decision is decide_remote_stand
//! (decide_remote_stand_tests). Covered by tests/publish_zit/catch_up.rs: behind_three_commits and
//! behind_two_weeks_and_thirty_commits (behind), absent_remote_branch_is_created_only_with_catch_up (absent) and
//! diverged_remote_is_not_pushed_or_backed_out_with_either_setting (diverged).

use crate::landing::{decide_remote_stand, PublishError, RemoteStand};
use crate::squash::{read_tip, LandRefs};
use gitio::{FetchRefOutcome, Git, Oid};

/// Fetches the remote's `refs/heads/<origin_branch>` onto `refs/wuji/fetched/<origin_branch>` (moving neither the
/// local origin nor integration); a remote without it is found None. Then decide_remote_stand with whether
/// `expected` is an ancestor of the found tip and, when it is not, whether the found tip is an ancestor of
/// `expected`. A failed fetch or ancestry check is Git; reading the fetched ref failing is Squash.
pub(crate) fn judge_remote(git: &Git, refs: &LandRefs, expected: &Oid) -> Result<Option<RemoteStand>, PublishError> {
    let origin_ref = format!("refs/heads/{}", refs.origin_branch);
    let fetched_ref = format!("refs/wuji/fetched/{}", refs.origin_branch);
    let outcome = git.fetch_ref(&refs.remote, &origin_ref, &fetched_ref).map_err(PublishError::Git)?;
    if outcome == FetchRefOutcome::MissingSource {
        return Ok(decide_remote_stand(None, false, false));
    }
    let found = read_tip(git, &fetched_ref).map_err(PublishError::Squash)?;
    let contains = git.is_ancestor(expected, &found).map_err(PublishError::Git)?;
    let behind = !contains && git.is_ancestor(&found, expected).map_err(PublishError::Git)?;
    Ok(decide_remote_stand(Some(found), contains, behind))
}
