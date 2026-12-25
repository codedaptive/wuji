use git_memory::GitMemory;
use wuji_api::GitRefs;
use wuji_types::{Oid, RefUpdate, UpdateRefsOutcome};

pub(crate) fn set_ref(git: &GitMemory, refname: &str, id: &Oid) {
    let update = RefUpdate { refname: refname.into(), old: None, new: id.clone() };
    assert_eq!(git.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated);
}
