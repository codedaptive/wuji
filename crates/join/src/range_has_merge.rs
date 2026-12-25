use wuji_api::{GitObjects, GitHistory};
use wuji_types::{JoinError, Oid};

pub(crate) fn range_has_merge<G: ?Sized + GitObjects + GitHistory>(git: &G, base: &Oid, tip: &Oid) -> Result<bool, JoinError> {
    for commit in git.rev_list(base, tip)? {
        if git.commit_info(&commit)?.parents.len() > 1 {
            return Ok(true);
        }
    }
    Ok(false)
}
