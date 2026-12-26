use gitio::Git;
use wuji_api::GitRefs;
use wuji_types::{GitError, Oid};

use super::is_wuji_ref;

pub fn keeper_tips(git: &Git, refs: &[(Oid, String)], origin: Option<&str>) -> Result<Vec<Oid>, GitError> {
    let origin = origin.map(|origin| format!("refs/heads/{origin}"));
    let mut keepers = Vec::new();
    for (oid, name) in refs {
        if origin.as_ref() == Some(name) || (name.starts_with("refs/heads/") && !is_wuji_ref(name)) {
            keepers.push(oid.clone());
        } else if name.starts_with("refs/tags/") {
            keepers.extend(git.rev_parse(&format!("{name}^{{commit}}"))?);
        }
    }
    Ok(keepers)
}
