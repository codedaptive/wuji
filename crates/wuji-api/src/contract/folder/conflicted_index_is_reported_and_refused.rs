use crate::contract::{checkout, tree};
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use std::path::Path;
use wuji_types::{IndexTreeError, StatusPaths};

pub fn conflicted_index_is_reported_and_refused<G, K, W>(
    make: impl Fn() -> (G, K, W),
    unmerge: impl Fn(&G, &Path, &str),
) where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, _write) = make();
    let old = checkout(&g);
    unmerge(&g, g.repo(), "a");
    let new = tree(&g, &[("a", b"next\n")]);
    for attempted in [false, true] {
        if attempted {
            assert_eq!(g.folder_move_with_receipts(g.repo(), &old, &new, &|_| false).unwrap_err().code, Some(128));
        }
        assert_eq!(g.status_paths(g.repo()).unwrap(), StatusPaths {
            changed: vec![], untracked: vec![], conflicted: vec!["a".into()],
        });
        assert_eq!(g.index_tree(g.repo()), Err(IndexTreeError::Unmerged { paths: vec!["a".into()] }));
    }
}
