use crate::contract::{commit, create_ref};
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use std::path::PathBuf;

pub fn sparse_set_refuses_a_tracked_file<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, _write) = make();
    let id = commit(&g, &[("top", b"top\n"), ("src/a", b"a\n"), ("src2/b", b"b\n")], &[], "base\n");
    create_ref(&g, "refs/heads/main", &id);
    g.write_blob_paths(g.repo(), &id, &["top".into(), "src/a".into(), "src2/b".into()]).unwrap();
    g.sparse_set(g.repo(), &["src".into()]).unwrap();
    for (add, paths, bad) in [
        (false, &["src2", "src/a"][..], "src/a"),
        (false, &["top"][..], "top"),
        (true, &["src/a"][..], "src/a"),
    ] {
        let paths: Vec<String> = paths.iter().map(|path| (*path).into()).collect();
        let error = if add { g.sparse_add(g.repo(), &paths) } else { g.sparse_set(g.repo(), &paths) }.unwrap_err();
        assert_eq!(error.code, Some(128), "{paths:?}");
        assert_eq!(error.stderr, format!("fatal: '{bad}' is not a directory; to treat it as a directory anyway, rerun with --skip-checks"), "{paths:?}");
        assert_eq!(g.sparse_list(g.repo()).unwrap(), [PathBuf::from("src")], "{paths:?}");
    }
    assert_eq!(g.sparse_set(g.repo(), &["./top".into()]), Ok(()));
    assert_eq!(g.sparse_list(g.repo()).unwrap(), [PathBuf::from("top")]);
}
