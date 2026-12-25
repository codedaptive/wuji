use crate::contract::{commit, create_ref, label};
use crate::{GitObjects, GitRefs};
use wuji_types::UpdateRefsOutcome;

pub fn update_refs_labelled_no_updates_moves_nothing<G, K>(make: impl Fn() -> (G, K))
where
    G: GitRefs + GitObjects,
{
    let (g, _keep) = make();
    let x = commit(&g, &[], &[], "root");
    create_ref(&g, "refs/heads/topic", &x);
    assert_eq!(g.update_refs_labelled(&[], Some(&label())).unwrap(), UpdateRefsOutcome::Updated);
    assert_eq!(g.read_ref("refs/heads/topic").unwrap(), Some(x.clone()));
    assert_eq!(g.list_refs("refs/").unwrap(), vec![(x, "refs/heads/topic".to_string())]);
}
