use wuji_api::{GitHistory, GitObjects, GitRefs, GitRemote};

use super::{discover_line, line_versions, ReleasesAnswer};
use crate::release::plan::{ReleaseError, ReleaseStore};
use crate::release::policy::read_release_policy;
use crate::squash::LandRefs;

pub fn releases<G>(git: &G, refs: &LandRefs) -> Result<ReleasesAnswer, ReleaseError>
where
    G: ?Sized + GitRefs + GitHistory + GitRemote + GitObjects,
{
    let refname = format!("refs/heads/{}", refs.origin_branch);
    let commit = git.read_ref(&refname).map_err(ReleaseError::Git)?.ok_or(ReleaseError::RefMissing { refname })?;
    let policy = read_release_policy(git, &commit, &refs.origin_branch, refs)
        .map_err(ReleaseError::Git)?
        .map_err(ReleaseError::Policy)?;
    let mut stores = vec![(ReleaseStore::Local, git.list_refs("refs/heads/").map_err(ReleaseError::Git)?)];
    for remote in &policy.remotes {
        stores.push((ReleaseStore::Remote(remote.clone()), git.ls_remote(remote, &[]).map_err(ReleaseError::Git)?));
    }
    let names: Vec<&str> = stores
        .iter()
        .flat_map(|(_, listed)| listed.iter().filter_map(|(_, refname)| refname.strip_prefix("refs/heads/")))
        .collect();
    let lines = line_versions(&policy.branches, &names)
        .iter()
        .map(|version| discover_line(git, &policy.branches, &stores, version))
        .collect::<Result<Vec<_>, _>>()
        .map_err(ReleaseError::Git)?;
    Ok(ReleasesAnswer { policy_commit: commit, lines })
}
