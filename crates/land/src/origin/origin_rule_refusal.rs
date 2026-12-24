use super::{held_entries, origin_rule_gap, OriginPush};
use crate::evidence::{evidence_for, read_evidence_rule};
use crate::landing::PublishError;
use std::path::Path;
use wuji_api::{FileSystem, GitObjects, GitRefs};
use wuji_types::GitError;

pub(crate) fn origin_rule_refusal<G: ?Sized + GitObjects + GitRefs, G2: ?Sized + GitObjects + GitRefs>(
    git: &G,
    origin_git: &G2,
    fs: &dyn FileSystem,
    push: &OriginPush<'_>,
    origin_common: &Path,
) -> Result<Option<String>, PublishError> {
    let (rule, hotfix) = read_evidence_rule(fs, origin_common)
        .map_err(|reason| PublishError::Git(GitError::refusal(vec![], reason)))?;
    let entries = held_entries(
        evidence_for(origin_git, push.new).map_err(PublishError::Git)?,
        evidence_for(git, push.new).map_err(PublishError::Git)?,
    );
    Ok(origin_rule_gap(rule.as_ref(), hotfix.as_ref(), &entries))
}
