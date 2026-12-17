use crate::contract::tree;
use crate::{GitHistory, GitObjects};
use std::path::PathBuf;

pub fn changed_files_names_differing_paths<G, K>(make: impl Fn() -> (G, K))
where
    G: GitHistory + GitObjects,
{
    let (g, _keep) = make();
    let a = tree(&g, &[("a", b"old"), ("b", b"gone"), ("keep", b"same")]);
    let b = tree(&g, &[("a", b"new"), ("c", b"gone"), ("keep", b"same")]);
    assert_eq!(g.changed_files(&a, &b).unwrap(), [PathBuf::from("a"), "b".into(), "c".into()]);
}
