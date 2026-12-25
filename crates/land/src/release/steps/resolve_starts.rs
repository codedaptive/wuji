use wuji_api::GitRefs;
use wuji_types::{GitError, Oid};

use crate::release::plan::{AddReleaseRequest, IdSource, PinnedRole, ReleaseOutcome};
use crate::release::policy::{newest_line_tag, LineVersion, ReleasePolicy};

type Starts = (Option<Vec<PinnedRole>>, Option<Vec<PinnedRole>>);

pub(crate) fn resolve_starts<G: ?Sized + GitRefs>(
    git: &G,
    request: &AddReleaseRequest,
    policy: &ReleasePolicy,
    version: &LineVersion,
    base: Option<&Oid>,
) -> Result<Result<Starts, ReleaseOutcome>, GitError> {
    let every_role = |id: &Oid, source: IdSource| -> Vec<PinnedRole> {
        let roles = policy.branches.iter().map(|branch| branch.role.clone());
        roles.map(|role| PinnedRole { role, id: id.clone(), source: source.clone() }).collect()
    };
    let defaults = match base {
        Some(base) => Some(every_role(base, IdSource::Base { branch: policy.base.clone() })),
        None => newest_line_tag(git, policy, version)?.map(|id| every_role(&id, IdSource::NewInRun)),
    };
    if request.from.is_none() && request.from_roles.is_empty() {
        return Ok(Ok((None, defaults)));
    }
    let bare = match request.from.as_deref().map(|rev| resolve(git, rev)).transpose()?.transpose() {
        Ok(bare) => bare,
        Err(outcome) => return Ok(Err(outcome)),
    };
    let mut given = Vec::with_capacity(policy.branches.len());
    for (i, branch) in policy.branches.iter().enumerate() {
        let from_flag = |id: Oid| PinnedRole { role: branch.role.clone(), id, source: IdSource::Given };
        let start = match request.from_roles.iter().find(|(role, _)| *role == branch.role) {
            Some((_, rev)) => resolve(git, rev)?.map(from_flag),
            None => bare
                .clone()
                .map(from_flag)
                .or_else(|| defaults.as_ref().map(|defaults| defaults[i].clone()))
                .ok_or_else(|| ReleaseOutcome::NoTagForVersion { version: version.clone() }),
        };
        match start {
            Ok(start) => given.push(start),
            Err(outcome) => return Ok(Err(outcome)),
        }
    }
    Ok(Ok((Some(given), defaults)))
}

fn resolve<G: ?Sized + GitRefs>(git: &G, rev: &str) -> Result<Result<Oid, ReleaseOutcome>, GitError> {
    Ok(git.rev_parse(rev)?.ok_or_else(|| ReleaseOutcome::UnknownRevision { rev: rev.to_string() }))
}
