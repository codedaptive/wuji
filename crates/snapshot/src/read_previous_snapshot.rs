use wuji_api::{GitObjects, GitRefs};
use crate::previous_snapshot::PreviousSnapshot;
use wuji_types::SnapshotError;

pub(crate) fn read_previous_snapshot<G>(
    git: &G,
    refname: &str,
) -> Result<Option<PreviousSnapshot>, SnapshotError>
where
    G: GitRefs + GitObjects + ?Sized,
{
    let Some(commit) = git.read_ref(refname).map_err(SnapshotError::Git)? else {
        return Ok(None);
    };
    let tree = git.commit_info(&commit).map_err(SnapshotError::Git)?.tree;
    Ok(Some(PreviousSnapshot { commit, tree }))
}
