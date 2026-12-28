use wuji_types::{Oid, PushLease, PushRef};

pub(crate) fn incoming_pushes(new: &Oid) -> Vec<PushRef> {
    vec![PushRef {
        refname: format!("refs/wuji/incoming/{new}/commit"),
        new: Some(new.clone()),
        lease: PushLease::Absent,
    }]
}
