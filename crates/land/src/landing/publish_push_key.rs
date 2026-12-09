//! publish_push_key: the key of a push intent moving the remote's origin branch, publish's and a hotfix's alike.
//! publish_push_key_tests covers it.

use crate::squash::LandRefs;
use gitio::Oid;

/// `publish-push:<remote>:refs/heads/<origin_branch>:<old>:<new>`, old being the push's lease (the word `absent` for
/// None, a push creating the branch): only the remote, the branch and the move, so a later run finds an intent left
/// open for the same move whatever its op id, change ID, actor or time (push_key_moves_to matches it by its new).
pub(crate) fn publish_push_key(refs: &LandRefs, old: Option<&Oid>, new: &Oid) -> String {
    let old = old.map_or_else(|| "absent".to_string(), Oid::to_string);
    format!("publish-push:{}:refs/heads/{}:{old}:{new}", refs.remote, refs.origin_branch)
}
