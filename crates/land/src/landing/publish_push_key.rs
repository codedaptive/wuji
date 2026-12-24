use crate::squash::LandRefs;
use wuji_types::Oid;

pub(crate) fn publish_push_key(refs: &LandRefs, old: Option<&Oid>, new: &Oid) -> String {
    let old = old.map_or_else(|| "absent".to_string(), Oid::to_string);
    format!("publish-push:{}:refs/heads/{}:{old}:{new}", refs.remote, refs.origin_branch)
}
