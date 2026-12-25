use crate::contract::checkout;
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use std::path::{Path, PathBuf};
use wuji_types::{NestedPin, Oid};

pub fn nested_pins_answers_a_pinned_folder<G, K, W>(
    make: impl Fn() -> (G, K, W),
    pin: impl Fn(&G, &Path, &str, &Oid),
) where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, _write) = make();
    let id = checkout(&g);
    let linked = g.repo().join("linked");
    g.worktree_add(&linked, &id, Some("topic")).unwrap();
    pin(&g, &linked, "nested", &id);
    assert_eq!(g.nested_pins(&linked).unwrap(), vec![NestedPin {
        path: PathBuf::from("nested"),
        commit: id.clone(),
    }]);
    assert!(g.nested_pins(g.repo()).unwrap().is_empty());
}
