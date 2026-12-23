// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::{GitError, RefUpdate, StatusPaths};

#[test]
fn status_paths() {
    let (git, files) = TestFiles::repo();
    let root = git.repo();
    let tree = git.tree_of_files(&[("src/a".into(), git.write_blob(b"base").unwrap())]).unwrap();
    let commit = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    git.update_refs(&[RefUpdate { refname: "refs/heads/main".into(), old: None, new: commit }]).unwrap();
    git.write_blob_paths(root, &tree, &["src/a".into()]).unwrap();
    let nested = git.lock().folder(root).unwrap().clone();
    git.lock().folders.insert(root.join("child"), nested);
    files.write_whole(&root.join("child/new"), b"nested").unwrap();
    assert_eq!(git.status_paths(root).unwrap(), StatusPaths::default());
    let empty = git.tree_of_files(&[]).unwrap();
    let staged = git.tree_of_files(&[("src/a".into(), git.write_blob(b"edit").unwrap())]).unwrap();
    for (index, local, sparse, changed, untracked) in [
        (&tree, vec![("src/a", "edit"), ("z", "extra"), ("b", "new")], false, vec!["src/a"], vec!["b", "z"]),
        (&tree, vec![("src/a", "edit"), ("new", "new")], false, vec!["src/a"], vec!["new"]),
        (&staged, vec![("src/a", "edit")], false, vec!["src/a"], vec![]),
        (&tree, vec![], false, vec!["src/a"], vec![]),
        (&empty, vec![("src/a", "base")], false, vec!["src/a"], vec!["src/a"]),
        (&tree, vec![], true, vec![], vec![]),
        (&tree, vec![("src/a", "edit")], true, vec!["src/a"], vec![]),
    ] {
        git.set_index(root, index).unwrap();
        if sparse {
            git.sparse_set(root, &["other".into()]).unwrap();
        }
        files.remove_file(&root.join("src/a")).unwrap();
        for (path, text) in &local {
            files.write_whole(&root.join(path), text.as_bytes()).unwrap();
        }
        assert_eq!(git.status_paths(root).unwrap(), StatusPaths {
            changed: changed.into_iter().map(Into::into).collect(),
            untracked: untracked.into_iter().map(Into::into).collect(),
            conflicted: vec![],
        }, "{index} {local:?} {sparse}");
        for (path, _) in local {
            files.remove_file(&root.join(path)).unwrap();
        }
    }
    git.zero_head(root).unwrap();
    assert_eq!(git.status_paths(root), Err(GitError {
        args: ["-c", "diff.autoRefreshIndex=false", "status", "--porcelain=v2", "-z",
            "--untracked-files=all", "--no-renames"].map(String::from).into(),
        code: Some(128), stderr: "fatal: bad object HEAD".into(),
    }), "zero HEAD");
}
