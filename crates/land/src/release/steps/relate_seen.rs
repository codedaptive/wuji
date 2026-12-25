use wuji_api::{GitHistory, GitObjects, GitRefs, GitRemote};

use super::{ensure_commit, ReleaseRun, RemoteFailure};
use crate::release::plan::{Relation, Seen};

pub(crate) fn relate_seen<G: ?Sized + GitObjects + GitRefs + GitRemote + GitHistory>(
    git: &G,
    run: &mut ReleaseRun,
    reference: Seen<'_>,
    found: Seen<'_>,
) -> Result<Relation, RemoteFailure> {
    let reference_here = ensure_commit(git, run, reference)?;
    let found_here = ensure_commit(git, run, found)?;
    if !(reference_here && found_here) {
        return Ok(Relation::Unknown);
    }
    if git.is_ancestor(reference.id, found.id).map_err(RemoteFailure::Git)? {
        return Ok(Relation::Ahead);
    }
    if git.is_ancestor(found.id, reference.id).map_err(RemoteFailure::Git)? {
        return Ok(Relation::Behind);
    }
    Ok(Relation::Diverged)
}
