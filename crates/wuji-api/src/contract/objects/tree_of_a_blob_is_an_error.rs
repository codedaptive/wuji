use crate::GitObjects;

pub fn tree_of_a_blob_is_an_error<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    assert!(g.tree_of(&g.write_blob(b"blob").unwrap()).is_err());
}
