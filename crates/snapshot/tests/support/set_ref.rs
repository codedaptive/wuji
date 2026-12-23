use git_memory::GitMemory;
use wuji_api::GitRefs;
use wuji_types::{Oid, RefUpdate, UpdateRefsOutcome};

pub fn set_ref(git: &GitMemory, name: &str, old: Option<&Oid>, new: &Oid) {
    let update = RefUpdate { refname: name.into(), old: old.cloned(), new: new.clone() };
    assert_eq!(git.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated);
}
