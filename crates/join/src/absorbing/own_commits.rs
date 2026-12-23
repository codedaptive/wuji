use wuji_api::{GitObjects, GitHistory};
use super::OwnSelection;
use wuji_types::{GitError, Oid};

pub(crate) fn own_commits<G: ?Sized + GitObjects + GitHistory>(git: &G, base: &Oid, t: &Oid, zone_tip: &Oid) -> Result<OwnSelection, GitError> {
    let all = git.first_parent_list(base, t)?;
    let mut rewritable = Vec::new();
    for commit in &all {
        if git.is_ancestor(commit, zone_tip)? {
            continue;
        }
        if git.commit_info(commit)?.parents.len() > 1 {
            return Ok(OwnSelection::Merge(commit.clone()));
        }
        rewritable.push(commit.clone());
    }
    Ok(OwnSelection::Commits { all, rewritable })
}
