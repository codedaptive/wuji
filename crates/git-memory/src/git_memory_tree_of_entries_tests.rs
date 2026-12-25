// codechi:test zut
use crate::test_files::TestFiles;
use std::{collections::BTreeSet, path::Path};
use wuji_api::GitObjects;
use wuji_types::{GitError, Oid, TreeEntryKind::{self, *}};

#[test]
fn tree_of_entries() {
    let (git, _) = TestFiles::repo();
    let blob = git.write_blob(b"x").unwrap();
    let tree = |kind: TreeEntryKind| git.tree_of_entries(&[("dir/a".into(), kind, blob.clone())]);
    let kinds = [File, ExecutableFile, Link, NestedRepository];
    let trees = kinds.map(|kind| tree(kind).unwrap());
    assert_eq!(trees.iter().collect::<BTreeSet<&Oid>>().len(), 4, "one id per kind: {trees:?}");
    for (kind, id) in kinds.into_iter().zip(&trees) {
        assert_eq!(git.tree_entry_kind(id, Path::new("dir/a")), Ok(Some(kind)));
    }
    assert_eq!(tree(Folder), Err(GitError::refusal(vec![], "invalid file: dir/a")));
}
