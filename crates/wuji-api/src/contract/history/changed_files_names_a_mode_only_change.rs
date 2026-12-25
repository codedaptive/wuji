use crate::{GitHistory, GitObjects};
use wuji_types::TreeEntryKind::{self, ExecutableFile, File, Link};
use wuji_types::Oid;

pub fn changed_files_names_a_mode_only_change<G, K>(
    make: impl Fn() -> (G, K),
    typed: impl Fn(&G, &[(&str, TreeEntryKind, &[u8])]) -> Oid,
) where
    G: GitHistory + GitObjects,
{
    let (g, _keep) = make();
    let a = typed(&g, &[("a", File, b"x"), ("l", File, b"t"), ("keep", File, b"same")]);
    let b = typed(&g, &[("a", ExecutableFile, b"x"), ("l", Link, b"t"), ("keep", File, b"same")]);
    let a = g.commit_tree(&a, &[], "before", None, None).unwrap();
    let b = g.commit_tree(&b, std::slice::from_ref(&a), "after", None, None).unwrap();
    assert_eq!(g.changed_files(&a, &b).unwrap(), vec![std::path::PathBuf::from("a"), "l".into()]);
}
