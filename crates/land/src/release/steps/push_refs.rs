use wuji_types::{PushLease, PushRef};

use crate::release::plan::JudgedStore;

pub(crate) fn push_refs(remote: &JudgedStore) -> Vec<PushRef> {
    remote
        .copies
        .iter()
        .map(|copy| PushRef {
            refname: format!("refs/heads/{}", copy.branch),
            new: Some(copy.found.clone().unwrap_or_else(|| copy.reference.clone())),
            lease: copy.found.clone().map_or(PushLease::Absent, PushLease::At),
        })
        .collect()
}
