use wuji_types::ProtectedRef;

use super::Config;

pub fn protected_refs(config: &Config, guard_protected: &[String]) -> Vec<ProtectedRef> {
    let mut refs = vec![ProtectedRef {
        refname: format!("refs/heads/{}", config.origin_branch),
        by: "Wuji config origin_branch".to_string(),
    }];
    refs.extend(guard_protected.iter().map(|name| ProtectedRef {
        refname: format!("refs/heads/{name}"),
        by: "Wuji guard.json protected".to_string(),
    }));
    refs
}
