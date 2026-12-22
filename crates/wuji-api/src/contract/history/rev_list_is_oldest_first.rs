use crate::contract::commit;
use crate::{GitHistory, GitObjects};

pub fn rev_list_is_oldest_first<G, K>(make: impl Fn() -> (G, K))
where
    G: GitHistory + GitObjects,
{
    let (g, _keep) = make();
    let id = commit(&g, &[], &[], "root");
    let middle = commit(&g, &[], std::slice::from_ref(&id), "middle");
    let tip = commit(&g, &[], std::slice::from_ref(&middle), "tip");
    assert_eq!(g.rev_list(&id, &tip).unwrap(), [middle, tip]);
}
