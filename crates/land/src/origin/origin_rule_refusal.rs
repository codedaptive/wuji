use super::{held_entries, origin_rule_gap, OriginPush};
use crate::evidence::{evidence_for, read_evidence_rule};
use crate::landing::PublishError;
use gitio::{Git, GitError};
use std::path::Path;

pub(crate) fn origin_rule_refusal(
    push: &OriginPush<'_>,
    origin: &Git,
    origin_common: &Path,
) -> Result<Option<String>, PublishError> {
    let (rule, hotfix) = read_evidence_rule(origin_common)
        .map_err(|reason| PublishError::Git(GitError::refusal(vec![], reason)))?;
    let entries = held_entries(
        evidence_for(origin, push.new).map_err(PublishError::Git)?,
        evidence_for(push.git, push.new).map_err(PublishError::Git)?,
    );
    Ok(origin_rule_gap(rule.as_ref(), hotfix.as_ref(), &entries))
}
