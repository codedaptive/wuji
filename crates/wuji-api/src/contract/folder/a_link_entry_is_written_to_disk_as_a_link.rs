use crate::contract::{checkout, create_ref};
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use std::path::Path;
use wuji_types::TreeEntryKind::{self, File, Link};
use wuji_types::{FolderMoveOutcome, Oid, StatusPaths};

enum Step {
    Fill,
    Cone(&'static str),
    Off,
}

pub fn a_link_entry_is_written_to_disk_as_a_link<G, K, W>(
    make: impl Fn() -> (G, K, W),
    typed: impl Fn(&G, &[(&str, TreeEntryKind, &[u8])]) -> Oid,
    link_target: impl Fn(&K, &Path) -> Option<Vec<u8>>,
) where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let mut failures = Vec::new();
    let check = |label: &str, keep: &K, path: &Path, written: bool| {
        let expected = written.then(|| b"target".to_vec());
        let actual = link_target(keep, path);
        (actual != expected).then(|| format!("{label}: expected link target {expected:?}, got {actual:?}"))
    };

    let (g, keep, _write) = make();
    checkout(&g);
    let tree = typed(&g, &[("a", File, b"base\n"), ("link", Link, b"target")]);
    g.write_blob_paths(g.repo(), &tree, &["link".into()]).unwrap();
    failures.extend(check("write_blob_paths", &keep, &g.repo().join("link"), true));

    let (g, keep, _write) = make();
    let old = typed(&g, &[("link", File, b"old")]);
    let old = g.commit_tree(&old, &[], "base\n", None, None).unwrap();
    create_ref(&g, "refs/heads/main", &old);
    g.write_blob_paths(g.repo(), &old, &["link".into()]).unwrap();
    let new = typed(&g, &[("link", Link, b"target")]);
    let outcome = g.folder_move_with_receipts(g.repo(), &old, &new, &|_| false).unwrap();
    if outcome != FolderMoveOutcome::Moved {
        failures.push(format!("folder_move over a tracked file: expected Moved, got {outcome:?}"));
    }
    failures.extend(check("folder_move over a tracked file", &keep, &g.repo().join("link"), true));

    for (label, first, step, written) in [
        ("worktree_fill", None, Step::Fill, true),
        ("sparse_set covering it", Some("src"), Step::Cone("other"), true),
        ("sparse_off", Some("src"), Step::Off, true),
        ("sparse_set narrowing it out", Some("other"), Step::Cone("src"), false),
    ] {
        let (g, keep, _write) = make();
        let tree = typed(&g, &[("top", File, b"top\n"), ("src/a", File, b"a\n"), ("other/link", Link, b"target")]);
        let id = g.commit_tree(&tree, &[], "base\n", None, None).unwrap();
        create_ref(&g, "refs/heads/main", &id);
        let path = g.repo().join("linked");
        let link = path.join("other/link");
        g.worktree_add(&path, &id, Some("topic")).unwrap();
        if let Some(cone) = first {
            g.sparse_set(&path, &[cone.into()]).unwrap();
        }
        failures.extend(check(&format!("{label}, before"), &keep, &link, first == Some("other")));
        match step {
            Step::Fill => g.worktree_fill(&path),
            Step::Cone(cone) => g.sparse_set(&path, &[cone.into()]),
            Step::Off => g.sparse_off(&path),
        }.unwrap();
        failures.extend(check(label, &keep, &link, written));
        let status = g.status_paths(&path).unwrap();
        if status != StatusPaths::default() {
            failures.push(format!("{label}: expected a clean status, got {status:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
