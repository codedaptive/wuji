use crate::evidence::evidence_prefix;
use wuji_api::GitRefs;
use wuji_types::{GitError, Oid};

pub(crate) fn evidence_pushes<'a, G: ?Sized + GitRefs>(
    git: &G,
    commits: impl IntoIterator<Item = &'a Oid>,
) -> Result<Vec<(String, Oid)>, GitError> {
    let mut pushes: Vec<(String, Oid)> = Vec::new();
    for commit in commits {
        for (oid, refname) in git.list_refs(&evidence_prefix(commit))? {
            if !pushes.iter().any(|(listed, _)| *listed == refname) {
                pushes.push((refname, oid));
            }
        }
    }
    Ok(pushes)
}
