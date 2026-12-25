use wuji_api::{GitFolder, GitObjects};
use crate::keeps_save_trailers::keeps_save_trailers;
use wuji_types::{SaveError, SnapshotError};
use wuji_types::{HookedCommitOutcome, Oid};

pub(crate) fn hooked_save_commit<G>(
    git: &G,
    tree: &Oid,
    parent: &Oid,
    message: String,
    pairs: &[(String, String)],
) -> Result<Oid, SaveError>
where
    G: GitFolder + GitObjects + ?Sized,
{
    let parents = std::slice::from_ref(parent);
    let (commit, text) = match git.commit_with_hooks(tree, parents, &message, None, None).map_err(SnapshotError::Git)? {
        HookedCommitOutcome::Committed { commit, message } => (commit, message),
        HookedCommitOutcome::Refused(refusal) => return Err(SaveError::HookRefused(refusal)),
    };
    if keeps_save_trailers(&git.trailers(&text).map_err(SnapshotError::Git)?, pairs) {
        return Ok(commit);
    }
    let message = git.with_trailers(&text, pairs).map_err(SnapshotError::Git)?;
    Ok(git.commit_tree(tree, parents, &message, None, None).map_err(SnapshotError::Git)?)
}
