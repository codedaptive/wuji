use wuji_api::{GitObjects, GitRefs, GitRemote};
use wuji_types::{GitError, Oid};

use super::ReleaseRun;
use crate::release::plan::ReleaseOutcome;
use crate::release::policy::{read_release_policy, ReleasePolicy};
use crate::squash::LandRefs;

pub(crate) fn settle_policy<G: ?Sized + GitObjects + GitRefs + GitRemote>(
    git: &G,
    refs: &LandRefs,
    run: &mut ReleaseRun,
    policy_at: Option<&str>,
) -> Result<Result<(Oid, ReleasePolicy), ReleaseOutcome>, GitError> {
    let (branch, commit) = match policy_at {
        Some(rev) => match git.rev_parse(rev)? {
            Some(commit) => (rev, commit),
            None => return Ok(Err(ReleaseOutcome::UnknownRevision { rev: rev.to_string() })),
        },
        None => {
            let refname = format!("refs/heads/{}", refs.origin_branch);
            let Some(commit) = git.read_ref(&refname)? else {
                return Ok(Err(ReleaseOutcome::RefMissing { refname }));
            };
            (refs.origin_branch.as_str(), commit)
        }
    };
    run.policy_commit = Some(commit.clone());
    let policy = match read_release_policy(git, &commit, branch, refs)? {
        Ok(policy) => policy,
        Err(refusal) => return Ok(Err(ReleaseOutcome::Policy(refusal))),
    };
    if policy_at.is_some() {
        run.notes.extend(policy_note(git, refs, &commit, &policy)?);
    }
    Ok(Ok((commit, policy)))
}

fn policy_note<G: ?Sized + GitObjects + GitRefs + GitRemote>(
    git: &G,
    refs: &LandRefs,
    pinned: &Oid,
    policy: &ReleasePolicy,
) -> Result<Option<String>, GitError> {
    let branch = &refs.origin_branch;
    let Some(tip) = git.read_ref(&format!("refs/heads/{branch}"))?.filter(|tip| tip != pinned) else {
        return Ok(None);
    };
    Ok(match read_release_policy(git, &tip, branch, refs)? {
        Ok(now) if now != *policy => Some(format!(
            "the policy at {branch} ({tip}) differs from --policy-at {pinned}: remotes now {}",
            now.remotes.join(", ")
        )),
        _ => None,
    })
}
