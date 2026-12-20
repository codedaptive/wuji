use crate::contract::{commit, create_ref};
use crate::{GitObjects, GitRefs};
use wuji_types::{Oid, RefUpdate, UpdateRefsOutcome};

pub fn update_refs_deletes_a_ref<G, K>(make: impl Fn() -> (G, K))
where
    G: GitRefs + GitObjects,
{
    let (g, _keep) = make();
    let id = commit(&g, &[], &[], "root");
    create_ref(&g, "refs/heads/topic", &id);
    let delete = RefUpdate {
        refname: "refs/heads/topic".into(),
        new: Oid::parse(&"0".repeat(id.as_str().len())).unwrap(),
        old: Some(id),
    };
    assert_eq!(g.update_refs(&[delete]).unwrap(), UpdateRefsOutcome::Updated);
    assert_eq!(g.read_ref("refs/heads/topic").unwrap(), None);
}
