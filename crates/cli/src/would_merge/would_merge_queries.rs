//! The git read ccwuji would-merge's answer replaces.

use wuji_types::{BaselineQuery, Oid};

/// `git log -p refs/heads/<integration_branch>..<commit>` over the whole tree (no paths): the squash's commits not
/// yet on the integration branch, which land's would_merge_settling merges into.
pub fn would_merge_queries(integration_branch: &str, commit: &Oid) -> Vec<BaselineQuery> {
    vec![BaselineQuery::LogPatches { range: format!("refs/heads/{integration_branch}..{commit}"), paths: vec![] }]
}
