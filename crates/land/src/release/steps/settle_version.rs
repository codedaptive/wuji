use wuji_api::{GitHistory, GitObjects, GitRefs};
use wuji_types::{GitError, Oid};

use crate::release::plan::ReleaseOutcome;
use crate::release::policy::{
    next_line_version, read_current_version, LineVersion, ReleaseAsk, ReleasePolicy, VersionSource,
};

pub(crate) fn settle_version<G: ?Sized + GitRefs + GitHistory + GitObjects>(
    git: &G,
    policy: &ReleasePolicy,
    ask: &ReleaseAsk,
) -> Result<Result<(LineVersion, Option<Oid>), ReleaseOutcome>, GitError> {
    if let ReleaseAsk::Version(version) = ask {
        return Ok(Ok((version.clone(), None)));
    }
    let refname = format!("refs/heads/{}", policy.base);
    let Some(base_id) = git.rev_parse(&refname)? else {
        return Ok(Err(ReleaseOutcome::RefMissing { refname }));
    };
    let current = read_current_version(git, policy, &base_id)?;
    Ok(match next_line_version(ask, current.as_ref()) {
        Some(version) => Ok((version, Some(base_id))),
        None => Err(ReleaseOutcome::NoVersion {
            looked_for: looked_for(&policy.version_source),
            base: policy.base.clone(),
            base_id,
        }),
    })
}

fn looked_for(source: &VersionSource) -> String {
    match source {
        VersionSource::Tags { tag } => tag.clone(),
        VersionSource::File { path, key } => format!("{path}:{key}"),
    }
}
