use crate::contract::{commit, create_ref};
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};

pub fn is_sparse_false_when_the_cone_covers_every_path<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, _write) = make();
    let id = commit(&g, &[("a", b"a\n"), ("one/b", b"b\n")], &[], "base\n");
    create_ref(&g, "refs/heads/main", &id);
    g.write_blob_paths(g.repo(), &id, &["a".into(), "one/b".into()]).unwrap();
    g.sparse_set(g.repo(), &["one".into()]).unwrap();
    assert_eq!(g.is_sparse(g.repo()), Ok(false));
    g.sparse_set(g.repo(), &["two".into()]).unwrap();
    assert_eq!(g.is_sparse(g.repo()), Ok(true));
}
