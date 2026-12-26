use crate::contract::{checkout, tree};
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;

pub fn a_leading_slash_path_from_a_subfolder_is_refused<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let mut failed = Vec::new();
    for name in ["sparse_set", "sparse_add", "write_blob_paths"] {
        let result = catch_unwind(AssertUnwindSafe(|| {
            let (g, _keep, write) = make();
            let id = checkout(&g);
            let linked = g.repo().join("linked");
            g.worktree_add(&linked, &id, Some("topic")).unwrap();
            write("linked/sub/file", b"keep");
            let sub = linked.join("sub");

            match name {
                "sparse_set" => {
                    assert_eq!(g.sparse_set(&sub, &["/x".into()]).err().and_then(|e| e.code), Some(128));
                    assert!(!g.is_sparse(&linked).unwrap());
                }
                "sparse_add" => {
                    g.sparse_set(&sub, &["one".into()]).unwrap();
                    assert_eq!(g.sparse_add(&sub, &["/y".into()]).err().and_then(|e| e.code), Some(128));
                    assert_eq!(g.sparse_list(&linked).unwrap(), [PathBuf::from("sub/one")]);
                }
                "write_blob_paths" => {
                    let t = tree(&g, &[("a", b"top"), ("sub/a", b"below")]);
                    assert_eq!(g.write_blob_paths(&sub, &t, &[PathBuf::from("/a")]).err().and_then(|e| e.code), Some(128));
                }
                _ => unreachable!(),
            }
        }));
        if result.is_err() { failed.push(name); }
        else { eprintln!("PASS row: {name}"); }
    }
    assert!(failed.is_empty(), "failed rows: {}", failed.join(", "));
}
