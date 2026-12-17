use crate::contract::{commit, create_ref};
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};

pub fn is_sparse_after_set_and_off<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, _write) = make();
    let id = commit(&g, &[("a", b"base\n"), ("two/b", b"b\n")], &[], "base\n");
    create_ref(&g, "refs/heads/main", &id);
    g.write_blob_paths(g.repo(), &id, &["a".into(), "two/b".into()]).unwrap();
    g.sparse_set(g.repo(), &["one".into()]).unwrap();
    assert!(g.is_sparse(g.repo()).unwrap());
    g.sparse_off(g.repo()).unwrap();
    assert!(!g.is_sparse(g.repo()).unwrap());
}
