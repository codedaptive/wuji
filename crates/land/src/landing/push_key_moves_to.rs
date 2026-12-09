//! push_key_moves_to: whether a push intent's key moves the remote's origin branch to a given commit, from any old
//! value. push_key_moves_to_tests covers it.

use crate::squash::LandRefs;
use gitio::Oid;

/// True when `key` is publish_push_key's form for `refs.remote` and `refs/heads/<origin_branch>` with new = `new` and
/// any old: a commit id or the word `absent`. So publish finds its push intent whether it leased at the landing's
/// expected origin or, catching up, at what the remote held.
pub(crate) fn push_key_moves_to(refs: &LandRefs, key: &str, new: &Oid) -> bool {
    let prefix = format!("publish-push:{}:refs/heads/{}:", refs.remote, refs.origin_branch);
    let suffix = format!(":{new}");
    key.strip_prefix(&prefix)
        .and_then(|rest| rest.strip_suffix(&suffix))
        .is_some_and(|old| old == "absent" || Oid::parse(old).is_ok())
}
