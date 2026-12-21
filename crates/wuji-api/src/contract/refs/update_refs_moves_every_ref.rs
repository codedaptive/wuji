use crate::contract::{commit, create_ref};
use crate::{GitObjects, GitRefs};
use wuji_types::{RefUpdate, UpdateRefsOutcome};

pub fn update_refs_moves_every_ref<G, K>(make: impl Fn() -> (G, K))
where
    G: GitRefs + GitObjects,
{
    let (g, _keep) = make();
    let id = commit(&g, &[], &[], "root");
    create_ref(&g, "refs/heads/topic", &id);
    let next = commit(&g, &[], &[], "next");
    let updates = [
        RefUpdate { refname: "refs/heads/new".into(), old: None, new: next.clone() },
        RefUpdate { refname: "refs/heads/topic".into(), old: Some(id), new: next.clone() },
    ];
    assert_eq!(g.update_refs(&updates).unwrap(), UpdateRefsOutcome::Updated);
    assert_eq!(g.read_ref("refs/heads/new").unwrap(), Some(next.clone()));
    assert_eq!(g.read_ref("refs/heads/topic").unwrap(), Some(next));
}
