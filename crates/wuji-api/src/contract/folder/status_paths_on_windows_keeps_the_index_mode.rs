use crate::contract::create_ref;
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::TreeEntryKind::{self, ExecutableFile};
use wuji_types::{Oid, StatusPaths};

pub fn status_paths_on_windows_keeps_the_index_mode<G, K, W>(
    make: impl Fn() -> (G, K, W),
    typed: impl Fn(&G, &[(&str, TreeEntryKind, &[u8])]) -> Oid,
) where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, write) = make();
    let tree = typed(&g, &[("a", ExecutableFile, b"base\n")]);
    let commit = g.commit_tree(&tree, &[], "base", None, None).unwrap();
    create_ref(&g, "refs/heads/main", &commit);
    g.set_index(g.repo(), &tree).unwrap();
    write("a", b"base\n");
    assert_eq!(g.status_paths(g.repo()).unwrap(), StatusPaths::default());
}
