use wuji_types::{Oid, PushLease, PushRef};

pub(crate) fn push_request(name: &str, id: &Oid) -> PushRef {
    PushRef { refname: name.into(), new: Some(id.clone()), lease: PushLease::Absent }
}
