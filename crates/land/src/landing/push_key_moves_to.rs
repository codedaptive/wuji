use crate::squash::LandRefs;
use wuji_types::Oid;

pub(crate) fn push_key_moves_to(refs: &LandRefs, key: &str, new: &Oid) -> bool {
    let prefix = format!("publish-push:{}:refs/heads/{}:", refs.remote, refs.origin_branch);
    let suffix = format!(":{new}");
    key.strip_prefix(&prefix)
        .and_then(|rest| rest.strip_suffix(&suffix))
        .is_some_and(|old| old == "absent" || Oid::parse(old).is_ok())
}
