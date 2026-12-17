
use oplog::ProtectedRef;

use super::Config;

pub fn protected_refs(config: &Config) -> Vec<ProtectedRef> {
    vec![ProtectedRef {
        refname: format!("refs/heads/{}", config.origin_branch),
        by: "Wuji config origin_branch".to_string(),
    }]
}
