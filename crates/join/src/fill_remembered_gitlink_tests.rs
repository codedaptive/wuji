// codechi:test zut
#[test]
fn fill_remembered_gitlink_side_rows() {
    use crate::fill_remembered::fill_remembered;
    use crate::resolution::resolution_key_at;
    use crate::write_resolution::write_resolution;
    use git_memory::GitMemory;
    use std::io::ErrorKind;
    use std::path::PathBuf;
    use system_memory::{Memory, Method};
    use wuji_api::{FileSystem, GitObjects, GitRepo};
    use wuji_types::GitError;
    use wuji_types::TreeEntryKind::{File, NestedRepository};

    for (case, base_kind, ours_kind, theirs_kind, filled) in [
        ("control: plain on all sides", File, File, File, true),
        ("gitlink on base", NestedRepository, File, File, false),
        ("gitlink on ours", File, NestedRepository, File, false),
        ("gitlink on theirs", File, File, NestedRepository, false),
    ] {
        let git = GitMemory::new("repo");
        let fs = Memory::new();
        let path = PathBuf::from("a");
        let base = git.write_blob(b"base").unwrap();
        let ours = git.write_blob(b"ours").unwrap();
        let theirs = git.write_blob(b"theirs").unwrap();
        let fixed = git.write_blob(b"fixed").unwrap();
        let key = format!("{base}-{ours}-{theirs}");
        write_resolution(&fs, &git.common_dir().unwrap(), &key, &fixed).unwrap();
        let side = |kind, blob| git.tree_of_entries(&[("a".into(), kind, blob)]).unwrap();
        let parent = git.commit_tree(&side(base_kind, base), &[], "base", None, None).unwrap();
        let tip = git.commit_tree(&side(ours_kind, ours.clone()), &[parent.clone()], "ours", None, None).unwrap();
        let source = git.commit_tree(&side(theirs_kind, theirs), &[parent.clone()], "theirs", None, None).unwrap();
        let tree = side(File, ours);
        let found = resolution_key_at(&git, &parent, &tip, &source, &path);
        if filled {
            assert_eq!(found, Ok(Some(key)), "{case}");
            let (new, kept) = fill_remembered(&git, &fs, &parent, &tip, &source, &tree, vec![path.clone()])
                .unwrap_or_else(|error| panic!("{case}: {error:?}"));
            assert_eq!(kept, Vec::<PathBuf>::new(), "{case}");
            assert_eq!(git.tree_entry(&new, &path), Ok(Some(fixed)), "{case}");
            continue;
        }
        assert_eq!(found, Ok(None), "{case}");
        let kind_err = GitError::refusal(vec![], "unexpected kind lookup");
        let common_err = GitError::refusal(vec![], "unexpected common dir lookup");
        let fill_err = GitError::refusal(vec![], "unexpected fill");
        git.fail_once("tree_entry_kind", kind_err.clone());
        git.fail_once("common_dir", common_err.clone());
        git.fail_once("tree_with_blobs", fill_err.clone());
        fs.fail_once(Method::Read, ErrorKind::PermissionDenied.into());
        let result = fill_remembered(&git, &fs, &parent, &tip, &source, &tree, vec![path.clone()]);
        assert_eq!(result, Ok((tree.clone(), vec![path.clone()])), "{case}");
        assert_eq!(git.tree_entry_kind(&tree, &path), Err(kind_err), "{case}");
        assert_eq!(git.common_dir(), Err(common_err), "{case}");
        assert_eq!(git.tree_with_blobs(&tree, &[]), Err(fill_err), "{case}");
        assert_eq!(fs.read(&path).map_err(|error| error.kind()), Err(ErrorKind::PermissionDenied), "{case}");
    }
}
