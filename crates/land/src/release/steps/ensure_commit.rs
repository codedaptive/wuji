use wuji_api::{GitObjects, GitRefs, GitRemote};
use wuji_types::FetchRefOutcome;

use super::{scratch_ref, ReleaseRun, RemoteFailure};
use crate::release::plan::{ReleaseStore, Seen};

pub(crate) fn ensure_commit<G: ?Sized + GitObjects + GitRefs + GitRemote>(
    git: &G,
    run: &mut ReleaseRun,
    seen: Seen<'_>,
) -> Result<bool, RemoteFailure> {
    let ReleaseStore::Remote(remote) = seen.store else {
        return Ok(true);
    };
    if git.commit_info(seen.id).is_ok() {
        return Ok(true);
    }
    if run.dry_run {
        run.missing.push(seen.id.clone());
        return Ok(false);
    }
    let scratch = scratch_ref(&run.op_id, remote, seen.branch);
    let fetched = git
        .fetch_ref(remote, &format!("refs/heads/{}", seen.branch), &scratch)
        .map_err(|error| RemoteFailure::from_read(remote, error))?;
    if fetched == FetchRefOutcome::Fetched {
        run.fetched.retain(|(name, _)| *name != scratch);
        if let Some(id) = git.read_ref(&scratch).map_err(RemoteFailure::Git)? {
            run.fetched.push((scratch, id));
        }
    }
    git.commit_info(seen.id).map_err(RemoteFailure::Git)?;
    Ok(true)
}
