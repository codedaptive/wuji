use crate::GitRefs;
use wuji_types::{Oid, RefUpdate, UpdateRefsOutcome};

pub(crate) fn create_ref(g: &impl GitRefs, name: &str, id: &Oid) {
    let update = RefUpdate { refname: name.into(), old: None, new: id.clone() };
    assert_eq!(g.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated);
}
