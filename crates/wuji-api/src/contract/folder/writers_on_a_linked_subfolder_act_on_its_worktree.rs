use crate::contract::{checkout, create_ref, tree};
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use std::path::{Path, PathBuf};

pub fn writers_on_a_linked_subfolder_act_on_its_worktree<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, write) = make();
    let id = checkout(&g);
    let linked = g.repo().join("linked");
    g.worktree_add(&linked, &id, Some("topic")).unwrap();
    write("linked/sub/file", b"keep");
    let sub = linked.join("sub");

    create_ref(&g, "refs/heads/other", &id);
    g.put_on_branch(&sub, "refs/heads/other", None).unwrap();
    assert_eq!(g.head(&linked).unwrap(), (Some("refs/heads/other".into()), Some(id.clone())));

    let t = tree(&g, &[("a", b"one")]);
    g.set_index(&sub, &t).unwrap();
    assert_eq!(g.index_tree(&linked).unwrap(), t);

    let t2 = tree(&g, &[("sub/b", b"from tree")]);
    assert!(g.write_blob_paths(&sub, &t2, &[PathBuf::from("b")]).is_ok());
    let index = g.index_tree(&linked).unwrap();
    assert_eq!(g.tree_entry(&index, Path::new("sub/b")).unwrap(), Some(g.tree_entry(&t2, Path::new("sub/b")).unwrap().unwrap()));
    assert_eq!(g.tree_entry(&index, Path::new("b")).unwrap(), None);

    g.sparse_set(&sub, &["one".into()]).unwrap();
    assert_eq!(g.sparse_list(&linked).unwrap(), [PathBuf::from("sub/one")]);

    g.sparse_add(&sub, &["two".into()]).unwrap();
    assert_eq!(g.sparse_list(&linked).unwrap(), [PathBuf::from("sub/one"), PathBuf::from("sub/two")]);
}
