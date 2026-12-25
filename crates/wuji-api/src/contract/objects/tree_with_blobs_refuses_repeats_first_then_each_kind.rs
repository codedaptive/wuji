use crate::GitObjects;
use wuji_types::TreeEntryKind::{self, File, Link};
use wuji_types::{GitError, Oid};

pub fn tree_with_blobs_refuses_repeats_first_then_each_kind<G, K>(
    make: impl Fn() -> (G, K),
    typed: impl Fn(&G, &[(&str, TreeEntryKind, &[u8])]) -> Oid,
) where
    G: GitObjects,
{
    let (g, _keep) = make();
    let base = typed(&g, &[("dir/inner", File, b"i"), ("file", File, b"f"), ("link", Link, b"target")]);
    let mut failures = Vec::new();
    for (paths, text) in [
        (&["dir"][..], "dir: the base tree holds a Folder, not a file"),
        (&["absent", "absent"][..], "absent: given more than once"),
        (&["link", "link"][..], "link: given more than once"),
        (&["absent", "file", "file"][..], "file: given more than once"),
    ] {
        let blobs: Vec<_> = paths.iter().map(|path| (path.to_string(), g.write_blob(b"new").unwrap())).collect();
        let actual = g.tree_with_blobs(&base, &blobs);
        let expected = Err(GitError::refusal(vec![], text));
        if actual != expected {
            failures.push(format!("{paths:?}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
