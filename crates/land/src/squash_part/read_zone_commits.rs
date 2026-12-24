use crate::squash::{read_wuji_request, SquashError};
use crate::squash_part::{SquashPartError, ZoneCommit};
use wuji_api::{GitHistory, GitObjects};
use wuji_types::Oid;

pub(crate) fn read_zone_commits<G: ?Sized + GitObjects + GitHistory>(
    git: &G,
    base: &Oid,
    tip: &Oid,
) -> Result<Vec<ZoneCommit>, SquashPartError> {
    git.rev_list(base, tip)
        .map_err(SquashError::Git)?
        .into_iter()
        .map(|commit| {
            let info = git.commit_info(&commit).map_err(SquashError::Git)?;
            let request = read_wuji_request(git, &info.message)?;
            Ok(ZoneCommit { commit, request, merge: info.parents.len() > 1 })
        })
        .collect()
}
