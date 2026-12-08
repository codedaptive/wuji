//! publish_push_key: the key of a push intent moving the remote's origin branch, publish's and a hotfix's alike.
//! publish_push_key_tests covers it.

use crate::squash::LandRefs;
use gitio::Oid;

/// `publish-push:<remote>:refs/heads/<origin_branch>:<expected>:<new>`: only the remote, the branch and the move, so
/// a later run finds an intent left open for the same move whatever its op id, change ID, actor or time.
pub(crate) fn publish_push_key(refs: &LandRefs, expected: &Oid, new: &Oid) -> String {
    format!("publish-push:{}:refs/heads/{}:{expected}:{new}", refs.remote, refs.origin_branch)
}
