//! read_zone_commits: a zone's commits after its base, each with its Wuji-Request and whether it is a merge.
//! No unit test: it runs git; taken_commits_tests and decide_order_tests cover what is decided from its answer.
//! Covered by tests/squash_part_zit through squash_part_with_commit_hooks: every case reads the zone here, and
//! refusal_cases.rs merge_in_zone_is_refused_without_writes reads a merge.

use crate::squash::SquashError;
use crate::squash_part::{SquashPartError, ZoneCommit};
use gitio::{Git, Oid};
use oplog::pick_wuji_trailers;

/// Each commit reachable from `tip` and not from `base`, oldest first, with its Wuji-Request read as request_commits
/// reads it (pick_wuji_trailers) and `merge` true when it has more than one parent. A failed git run is
/// SquashError::Git and a malformed Wuji-Change-Id SquashError::ChangeId, each as Squash.
pub(crate) fn read_zone_commits(git: &Git, base: &Oid, tip: &Oid) -> Result<Vec<ZoneCommit>, SquashPartError> {
    git.rev_list(base, tip)
        .map_err(SquashError::Git)?
        .into_iter()
        .map(|commit| {
            let info = git.commit_info(&commit).map_err(SquashError::Git)?;
            let pairs = git.trailers(&info.message).map_err(SquashError::Git)?;
            let request = pick_wuji_trailers(&pairs).map_err(SquashError::ChangeId)?.request;
            Ok(ZoneCommit { commit, request, merge: info.parents.len() > 1 })
        })
        .collect()
}
