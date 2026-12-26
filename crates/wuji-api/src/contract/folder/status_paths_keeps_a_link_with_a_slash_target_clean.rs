use crate::contract::create_ref;
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::TreeEntryKind::{self, File, Link};
use wuji_types::{Oid, StatusPaths};

pub fn status_paths_keeps_a_link_with_a_slash_target_clean<G, K, W>(
    make: impl Fn() -> (G, K, W),
    typed: impl Fn(&G, &[(&str, TreeEntryKind, &[u8])]) -> Oid,
) where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, _write) = make();
    let tree = typed(&g, &[("dir/real", File, b"real\n"), ("link", Link, b"dir/real")]);
    let commit = g.commit_tree(&tree, &[], "base", None, None).unwrap();
    create_ref(&g, "refs/heads/main", &commit);
    g.set_index(g.repo(), &tree).unwrap();
    g.write_blob_paths(g.repo(), &tree, &["dir/real".into(), "link".into()]).unwrap();
    let actual = g.status_paths(g.repo()).unwrap();
    assert_eq!(actual, StatusPaths::default(), "link to dir/real: expected a clean status, got {actual:?}");
}
