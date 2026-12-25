use crate::contract::{commit, create_ref, label};
use crate::{GitObjects, GitRefs};
use wuji_types::{Oid, RefUpdate, UpdateRefsOutcome};

pub fn update_refs_labelled_same_id_guard_deleted_moves_nothing<G, K>(make: impl Fn() -> (G, K))
where
    G: GitRefs + GitObjects,
{
    let (g, _keep) = make();
    let x = commit(&g, &[], &[], "root");
    create_ref(&g, "refs/heads/topic", &x);
    let n = commit(&g, &[], &[], "next");
    let delete_topic = RefUpdate {
        refname: "refs/heads/topic".into(),
        new: Oid::parse(&"0".repeat(x.as_str().len())).unwrap(),
        old: Some(x.clone()),
    };
    assert_eq!(g.update_refs(&[delete_topic]).unwrap(), UpdateRefsOutcome::Updated);
    let updates = [
        RefUpdate { refname: "refs/heads/new".into(), old: None, new: n },
        RefUpdate { refname: "refs/heads/topic".into(), old: Some(x.clone()), new: x },
    ];
    assert_eq!(g.update_refs_labelled(&updates, Some(&label())).unwrap(), UpdateRefsOutcome::Stale {
        refname: "refs/heads/topic".into(),
    });
    assert_eq!(g.read_ref("refs/heads/new").unwrap(), None);
    assert_eq!(g.read_ref("refs/heads/topic").unwrap(), None);
}
