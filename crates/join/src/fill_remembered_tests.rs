// codechi:test zut
#[test]
fn a_path_that_is_not_unicode_is_kept_and_never_filled() {
    use crate::fill_remembered::fill_remembered;
    use crate::not_unicode_path::not_unicode_path;
    use crate::write_resolution::write_resolution;
    use git_memory::GitMemory;
    use system_memory::Memory;
    use wuji_api::{GitObjects, GitRepo};
    use wuji_types::GitError;

    let git = GitMemory::new("repo");
    let fs = Memory::new();
    let path = not_unicode_path("a", "b");
    let base = git.write_blob(b"base").unwrap();
    let ours = git.write_blob(b"ours").unwrap();
    let theirs = git.write_blob(b"theirs").unwrap();
    let fixed = git.write_blob(b"fixed").unwrap();
    let key = format!("{base}-{ours}-{theirs}");
    write_resolution(&fs, &git.common_dir().unwrap(), &key, &fixed).unwrap();
    let side = |blob| git.tree_of_files(&[(path.to_string_lossy().into_owned(), blob)]).unwrap();
    let parent = git.commit_tree(&side(base), &[], "base", None, None).unwrap();
    let tree = side(ours);
    let tip = git.commit_tree(&tree, &[parent.clone()], "ours", None, None).unwrap();
    let source = git.commit_tree(&side(theirs), &[parent.clone()], "theirs", None, None).unwrap();
    let lookup = GitError::refusal(vec![], "unexpected key lookup");
    let kind = GitError::refusal(vec![], "unexpected kind lookup");
    let fill = GitError::refusal(vec![], "unexpected fill");
    git.fail_once("tree_entry_typed", lookup.clone());
    git.fail_once("tree_entry_kind", kind.clone());
    git.fail_once("tree_with_blobs", fill.clone());
    let result = fill_remembered(&git, &fs, &parent, &tip, &source, &tree, vec![path.clone()]);
    assert_eq!(result, Ok((tree.clone(), vec![path.clone()])));
    assert_eq!(git.tree_entry_typed(&parent, &path), Err(wuji_types::TreeEntryError::Git(lookup)));
    assert_eq!(git.tree_entry_kind(&tree, &path), Err(kind));
    assert_eq!(git.tree_with_blobs(&tree, &[]), Err(fill));
}
