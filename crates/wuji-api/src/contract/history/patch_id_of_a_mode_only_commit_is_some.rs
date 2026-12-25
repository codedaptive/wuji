use crate::{GitHistory, GitObjects};
use wuji_types::TreeEntryKind::{self, ExecutableFile, File};
use wuji_types::Oid;

pub fn patch_id_of_a_mode_only_commit_is_some<G, K>(
    make: impl Fn() -> (G, K),
    typed: impl Fn(&G, &[(&str, TreeEntryKind, &[u8])]) -> Oid,
) where
    G: GitHistory + GitObjects,
{
    let (g, _keep) = make();
    let file = typed(&g, &[("a", File, b"x\n")]);
    let executable = typed(&g, &[("a", ExecutableFile, b"x\n")]);
    let parent = g.commit_tree(&file, &[], "file", None, None).unwrap();
    let child = g.commit_tree(&executable, &[parent], "executable", None, None).unwrap();
    let reverse = g.commit_tree(&file, std::slice::from_ref(&child), "file again", None, None).unwrap();
    let patch = g.patch_id(&child).unwrap();
    let reverse_patch = g.patch_id(&reverse).unwrap();
    assert!(patch.is_some());
    assert!(reverse_patch.is_some());
    assert_ne!(patch, reverse_patch);
}
