use crate::contract::checkout;
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::StatusPaths;

pub fn sparse_add_refuses_a_folder_that_is_not_sparse<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, _write) = make();
    checkout(&g);
    let error = g.sparse_add(g.repo(), &["two".into()]).unwrap_err();
    assert_eq!(error.code, Some(128));
    assert!(error.stderr.contains("no sparse-checkout to add to"));
    assert!(!g.is_sparse(g.repo()).unwrap());
    assert_eq!(g.status_paths(g.repo()).unwrap(), StatusPaths::default());
}
