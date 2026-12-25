use crate::contract::create_ref;
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use std::path::Path;
use wuji_types::TreeEntryKind::{self, File, Link};
use wuji_types::{Oid, StatusPaths};

pub fn status_paths_reports_a_plain_file_holding_a_link_text_changed<G, K, W>(
    make: impl Fn() -> (G, K, W),
    typed: impl Fn(&G, &[(&str, TreeEntryKind, &[u8])]) -> Oid,
    place: impl Fn(&K, &Path, TreeEntryKind, &[u8]),
) where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let cases = [
        ("link on disk", Link, StatusPaths::default()),
        ("plain file on disk", File, StatusPaths { changed: vec!["link".into()], ..Default::default() }),
    ];
    let mut failures = Vec::new();
    for (label, work_kind, expected) in cases {
        let (g, keep, _write) = make();
        let tree = typed(&g, &[("link", Link, b"target")]);
        let commit = g.commit_tree(&tree, &[], "base", None, None).unwrap();
        create_ref(&g, "refs/heads/main", &commit);
        g.set_index(g.repo(), &tree).unwrap();
        place(&keep, &g.repo().join("link"), work_kind, b"target");
        let actual = g.status_paths(g.repo()).unwrap();
        if actual != expected {
            failures.push(format!("{label}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
