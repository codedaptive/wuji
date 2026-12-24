use crate::GitMemory;
use wuji_api::{GitHistory, GitRefs};
use wuji_types::{Oid, RefUpdate, ReplayOutcome};

pub(crate) fn replay_tip(git: &GitMemory, base: &Oid, onto: &Oid, tip: Oid, name: &str) -> Oid {
    git.update_refs(&[RefUpdate { refname: name.into(), old: None, new: tip.clone() }]).unwrap();
    let ReplayOutcome::Replayed(updates) = git.replay(onto, onto, base, name).unwrap() else {
        panic!("unexpected conflict: {name}");
    };
    let [update] = updates.as_slice() else { panic!("expected one update: {name}") };
    assert_eq!(update.refname, name);
    assert_eq!(update.old, Some(tip));
    update.new.clone()
}
