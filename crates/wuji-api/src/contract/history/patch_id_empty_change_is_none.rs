use crate::contract::commit;
use crate::{GitHistory, GitObjects};

pub fn patch_id_empty_change_is_none<G, K>(make: impl Fn() -> (G, K))
where
    G: GitHistory + GitObjects,
{
    let (g, _keep) = make();
    let id = commit(&g, &[], &[], "root");
    assert_eq!(g.patch_id(&id).unwrap(), None);
}
