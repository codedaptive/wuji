use crate::{GitHistory, GitObjects};
use wuji_types::TreeEntryKind::{self, ExecutableFile, File};
use wuji_types::{MergeTreeOutcome, Oid};

pub fn merge_tree_mode_only_change_is_clean_and_keeps_executable<G, K>(
    make: impl Fn() -> (G, K),
    typed: impl Fn(&G, &[(&str, TreeEntryKind, &[u8])]) -> Oid,
) where
    G: GitHistory + GitObjects,
{
    let (g, _keep) = make();
    let unchanged = typed(&g, &[("a", File, b"base\n")]);
    let ours = typed(&g, &[("a", ExecutableFile, b"base\n")]);
    let base = g.commit_tree(&unchanged, &[], "base", None, None).unwrap();
    let ours = g.commit_tree(&ours, std::slice::from_ref(&base), "ours", None, None).unwrap();
    let theirs = g.commit_tree(&unchanged, std::slice::from_ref(&base), "theirs", None, None).unwrap();
    let expected = typed(&g, &[("a", ExecutableFile, b"base\n")]);
    assert_eq!(g.merge_tree(&ours, Some(&base), &ours, &theirs).unwrap(), MergeTreeOutcome::Clean(expected));
}
