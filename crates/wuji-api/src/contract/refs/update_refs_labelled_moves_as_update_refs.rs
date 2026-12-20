use crate::contract::{commit, label};
use crate::{GitObjects, GitRefs};
use wuji_types::{RefUpdate, UpdateRefsOutcome};

pub fn update_refs_labelled_moves_as_update_refs<G, K>(make: impl Fn() -> (G, K))
where
    G: GitRefs + GitObjects,
{
    let (g, _keep) = make();
    let id = commit(&g, &[], &[], "root");
    let update = RefUpdate { refname: "refs/heads/topic".into(), old: None, new: id.clone() };
    assert_eq!(g.update_refs_labelled(&[update], Some(&label())).unwrap(), UpdateRefsOutcome::Updated);
    assert_eq!(g.read_ref("refs/heads/topic").unwrap(), Some(id));
}
