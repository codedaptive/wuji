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

#[test]
fn fill_remembered_kind_rows() {
    use crate::fill_remembered::fill_remembered;
    use crate::resolution::resolution_key_at;
    use crate::write_resolution::write_resolution;
    use git_memory::GitMemory;
    use std::path::PathBuf;
    use system_memory::Memory;
    use wuji_api::{GitObjects, GitRepo};
    use wuji_types::TreeEntryKind;

    for (case, side_kind, conflicted_kind, filled) in [
        ("plain file", TreeEntryKind::File, TreeEntryKind::File, Some(TreeEntryKind::File)),
        ("executable file", TreeEntryKind::ExecutableFile, TreeEntryKind::ExecutableFile, Some(TreeEntryKind::ExecutableFile)),
        ("link", TreeEntryKind::Link, TreeEntryKind::Link, None),
        ("nested repository", TreeEntryKind::File, TreeEntryKind::NestedRepository, None),
    ] {
        let git = GitMemory::new("repo");
        let fs = Memory::new();
        let path_string = String::from("a");
        let path = PathBuf::from("a");
        let base = git.write_blob(b"base").unwrap();
        let ours = git.write_blob(b"ours").unwrap();
        let theirs = git.write_blob(b"theirs").unwrap();
        let fixed = git.write_blob(b"fixed").unwrap();
        let key = format!("{base}-{ours}-{theirs}");
        write_resolution(&fs, &git.common_dir().unwrap(), &key, &fixed).unwrap();
        let side = |blob| git.tree_of_entries(&[(path_string.clone(), side_kind, blob)]).unwrap();
        let parent = git.commit_tree(&side(base), &[], "base", None, None).unwrap();
        let tip = git.commit_tree(&side(ours.clone()), &[parent.clone()], "ours", None, None).unwrap();
        let source = git.commit_tree(&side(theirs), &[parent.clone()], "theirs", None, None).unwrap();
        let tree = git.tree_of_entries(&[(path_string, conflicted_kind, ours)]).unwrap();
        assert_eq!(resolution_key_at(&git, &parent, &tip, &source, &path), Ok(Some(key.clone())), "{case}");
        let result = fill_remembered(&git, &fs, &parent, &tip, &source, &tree, vec![path.clone()]);
        if let Some(kind) = filled {
            let (new, kept) = result.unwrap_or_else(|error| panic!("{case}: {error:?}"));
            assert_eq!(kept, Vec::<PathBuf>::new(), "{case}");
            assert_eq!(git.tree_entry(&new, &path), Ok(Some(fixed)), "{case}");
            assert_eq!(git.tree_entry_kind(&new, &path), Ok(Some(kind)), "{case}");
        } else {
            assert_eq!(result, Ok((tree.clone(), vec![path.clone()])), "{case}");
        }
    }
}
