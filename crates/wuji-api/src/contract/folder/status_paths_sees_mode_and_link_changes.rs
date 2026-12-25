use crate::contract::create_ref;
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use std::path::Path;
use wuji_types::TreeEntryKind::{self, ExecutableFile, File, Link};
use wuji_types::{Oid, StatusPaths};

pub fn status_paths_sees_mode_and_link_changes<G, K, W>(
    make: impl Fn() -> (G, K, W),
    typed: impl Fn(&G, &[(&str, TreeEntryKind, &[u8])]) -> Oid,
    place: impl Fn(&K, &Path, TreeEntryKind, &[u8]),
) where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let cases = [
        ("worktree mode-only", ExecutableFile, ExecutableFile, File, false, true),
        ("index mode-only", File, ExecutableFile, ExecutableFile, false, true),
        ("file to link", File, File, Link, false, true),
        ("untracked link", File, File, File, true, false),
        ("unchanged", ExecutableFile, ExecutableFile, ExecutableFile, false, false),
    ];
    let mut failures = Vec::new();
    for (label, head_kind, index_kind, work_kind, untracked, changed) in cases {
        let (g, keep, _write) = make();
        let head = typed(&g, &[("a", head_kind, b"base\n")]);
        let commit = g.commit_tree(&head, &[], "base", None, None).unwrap();
        create_ref(&g, "refs/heads/main", &commit);
        let index = typed(&g, &[("a", index_kind, b"base\n")]);
        g.set_index(g.repo(), &index).unwrap();
        place(&keep, &g.repo().join("a"), work_kind, b"base\n");
        if untracked {
            place(&keep, &g.repo().join("l"), Link, b"a");
        }
        let expected = StatusPaths {
            changed: if changed { vec!["a".into()] } else { vec![] },
            untracked: if untracked { vec!["l".into()] } else { vec![] },
            conflicted: vec![],
        };
        let actual = g.status_paths(g.repo()).unwrap();
        if actual != expected {
            failures.push(format!("{label}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
