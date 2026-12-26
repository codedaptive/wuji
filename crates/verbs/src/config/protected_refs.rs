use wuji_types::ProtectedRef;

use super::Config;

pub fn protected_refs(config: &Config, guard_protected: &[String]) -> Vec<ProtectedRef> {
    let origin = config.origin_branch.iter().map(|branch| ProtectedRef {
        refname: format!("refs/heads/{branch}"),
        by: "Wuji config origin_branch".to_string(),
    });
    let guarded = guard_protected.iter().map(|name| ProtectedRef {
        refname: format!("refs/heads/{name}"),
        by: "Wuji guard.json protected".to_string(),
    });
    origin.chain(guarded).collect()
}
