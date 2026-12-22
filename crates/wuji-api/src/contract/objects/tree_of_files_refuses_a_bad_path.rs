use crate::GitObjects;

pub fn tree_of_files_refuses_a_bad_path<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    let blob = g.write_blob(b"x").unwrap();
    assert_eq!(g.tree_of_files(&[("a/../b".into(), blob)]).unwrap_err().code, None);
}
