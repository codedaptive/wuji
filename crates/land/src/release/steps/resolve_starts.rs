use wuji_api::GitRefs;
use wuji_types::{GitError, Oid};

use crate::release::plan::{AddReleaseRequest, ReleaseOutcome};
use crate::release::policy::{newest_line_tag, LineVersion, ReleasePolicy};

type Starts = (Option<Vec<Oid>>, Option<Vec<Oid>>);

pub(crate) fn resolve_starts<G: ?Sized + GitRefs>(
    git: &G,
    request: &AddReleaseRequest,
    policy: &ReleasePolicy,
    version: &LineVersion,
    base: Option<&Oid>,
) -> Result<Result<Starts, ReleaseOutcome>, GitError> {
    let count = policy.branches.len();
    let defaults = match base {
        Some(base) => Some(vec![base.clone(); count]),
        None => newest_line_tag(git, policy, version)?.map(|id| vec![id; count]),
    };
    if request.from.is_none() && request.from_roles.is_empty() {
        return Ok(Ok((None, defaults)));
    }
    let bare = match request.from.as_deref().map(|rev| resolve(git, rev)).transpose()?.transpose() {
        Ok(bare) => bare,
        Err(outcome) => return Ok(Err(outcome)),
    };
    let mut given = Vec::with_capacity(count);
    for (i, branch) in policy.branches.iter().enumerate() {
        let id = match request.from_roles.iter().find(|(role, _)| *role == branch.role) {
            Some((_, rev)) => resolve(git, rev)?,
            None => bare
                .clone()
                .or_else(|| defaults.as_ref().map(|ids| ids[i].clone()))
                .ok_or_else(|| ReleaseOutcome::NoTagForVersion { version: version.clone() }),
        };
        match id {
            Ok(id) => given.push(id),
            Err(outcome) => return Ok(Err(outcome)),
        }
    }
    Ok(Ok((Some(given), defaults)))
}

fn resolve<G: ?Sized + GitRefs>(git: &G, rev: &str) -> Result<Result<Oid, ReleaseOutcome>, GitError> {
    Ok(git.rev_parse(rev)?.ok_or_else(|| ReleaseOutcome::UnknownRevision { rev: rev.to_string() }))
}
