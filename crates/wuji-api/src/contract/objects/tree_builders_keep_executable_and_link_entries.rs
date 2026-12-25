use crate::GitObjects;
use wuji_types::TreeEntryKind::{self, ExecutableFile, File, Link};
use wuji_types::{GitError, Oid};

pub fn tree_builders_keep_executable_and_link_entries<G, K>(
    make: impl Fn() -> (G, K),
    typed: impl Fn(&G, &[(&str, TreeEntryKind, &[u8])]) -> Oid,
) where
    G: GitObjects,
{
    let (g, _keep) = make();
    let base = typed(&g, &[("exec", ExecutableFile, b"x"), ("file", File, b"f"), ("link", Link, b"target")]);
    let new = g.write_blob(b"new").unwrap();
    for (path, expected) in [
        ("file", Ok(typed(&g, &[("exec", ExecutableFile, b"x"), ("file", File, b"new"), ("link", Link, b"target")]))),
        ("exec", Ok(typed(&g, &[("exec", ExecutableFile, b"new"), ("file", File, b"f"), ("link", Link, b"target")]))),
        ("link", Err(GitError::refusal(vec![], "link: the base tree holds a Link, not a file"))),
    ] {
        assert_eq!(g.tree_with_blobs(&base, &[(path.into(), new.clone())]), expected, "tree_with_blobs: {path}");
    }
    for (path, from, expected) in [
        (
            "file",
            typed(&g, &[("file", File, b"g")]),
            typed(&g, &[("exec", ExecutableFile, b"x"), ("file", File, b"g"), ("link", Link, b"target")]),
        ),
        (
            "exec",
            typed(&g, &[("exec", ExecutableFile, b"y")]),
            typed(&g, &[("exec", ExecutableFile, b"y"), ("file", File, b"f"), ("link", Link, b"target")]),
        ),
    ] {
        assert_eq!(
            g.tree_with_paths_answered(&base, &from, &[path.into()]), Ok(expected), "tree_with_paths_answered: {path}",
        );
    }
}
