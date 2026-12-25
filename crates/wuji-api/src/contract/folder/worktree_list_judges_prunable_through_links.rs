use crate::contract::checkout;
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use std::path::Path;

pub fn worktree_list_judges_prunable_through_links<G, K, W>(
    make: impl Fn() -> (G, K, W),
    gone: impl Fn(&K, &Path),
    link: impl Fn(&K, &Path, &Path),
) where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, keep, _write) = make();
    let id = checkout(&g);
    let door = g.repo().join("door");
    link(&keep, g.repo(), &door);
    let through = g.repo().join("x");
    g.worktree_add(&door.join("x"), &id, Some("through")).unwrap();
    let replaced = g.repo().join("replaced");
    g.worktree_add(&replaced, &id, Some("replaced")).unwrap();
    gone(&keep, &replaced);
    link(&keep, g.repo(), &replaced);
    let entries = g.worktree_list().unwrap();
    for (name, path) in [("symlinked parent", through), ("resolving replacement link", replaced)] {
        assert!(!entries.iter().find(|entry| entry.path == path).unwrap().prunable, "{name}");
    }
}
