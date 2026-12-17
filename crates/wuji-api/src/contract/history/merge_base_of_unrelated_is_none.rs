use crate::contract::commit;
use crate::{GitHistory, GitObjects};

pub fn merge_base_of_unrelated_is_none<G, K>(make: impl Fn() -> (G, K))
where
    G: GitHistory + GitObjects,
{
    let (g, _keep) = make();
    let id = commit(&g, &[], &[], "root");
    let other = commit(&g, &[], &[], "other");
    assert_eq!(g.merge_base(&id, &other).unwrap(), None);
}
