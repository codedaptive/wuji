// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::{FolderMoveOutcome::{Moved, Refused}, RefUpdate, StatusPaths};

#[test]
fn mark_ignored() {
    let (git, files) = TestFiles::repo();
    let root = git.repo();
    assert!(git.mark_ignored(&root.join("missing"), "p").is_err(), "not a worktree");
    let tree = git.tree_of_files(&[("tracked".into(), git.write_blob(b"base").unwrap())]).unwrap();
    let commit = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    git.update_refs(&[RefUpdate { refname: "refs/heads/main".into(), old: None, new: commit }]).unwrap();
    git.set_index(root, &tree).unwrap();
    for path in ["tracked", "p", "build/cache", "builder"] {
        files.write_whole(&root.join(path), b"edit").unwrap();
    }
    for path in ["tracked", "p", "build"] {
        git.mark_ignored(root, path).unwrap();
    }
    assert_eq!(git.status_paths(root).unwrap(), StatusPaths {
        changed: vec!["tracked".into()], untracked: vec!["builder".into()], conflicted: vec![],
    }, "ignore untracked file and descendants only");
    let empty = git.tree_of_files(&[]).unwrap();
    let commit = git.commit_tree(&empty, &[], "empty", None, None).unwrap();
    let linked = root.join("linked");
    git.worktree_add(&linked, &commit, None).unwrap();
    files.make_link(root, &root.join("door"));
    git.mark_ignored(&root.join("door/linked"), "p").unwrap();
    for path in ["p", "q"] {
        files.write_whole(&linked.join(path), b"edit").unwrap();
    }
    assert_eq!(git.status_paths(&linked).unwrap(), StatusPaths {
        changed: vec![], untracked: vec!["q".into()], conflicted: vec![],
    }, "through a symlinked parent");

    for (case, marked, outcome, disk) in [
        ("ignored obstruction", true, Moved, b"new".as_slice()),
        ("unmarked obstruction", false, Refused(vec!["p".into()]), b"mine".as_slice()),
    ] {
        let (git, files) = TestFiles::repo();
        let root = git.repo();
        let base = git.tree_of_files(&[]).unwrap();
        let target = git.tree_of_files(&[("p".into(), git.write_blob(b"new").unwrap())]).unwrap();
        git.set_index(root, &base).unwrap();
        git.mark_ignored(root, "build").unwrap();
        if marked {
            git.mark_ignored(root, "p").unwrap();
        }
        files.write_whole(&root.join("p"), b"mine").unwrap();
        files.write_whole(&root.join("build/cache"), b"cache").unwrap();
        let result = git.folder_move_with_receipts(root, &base, &target, &|_| false).unwrap();
        assert_eq!(result, outcome, "{case}");
        assert_eq!(git.index_tree(root).unwrap(), if marked { target } else { base }, "{case}");
        assert_eq!(files.read(&root.join("p")).unwrap().as_deref(), Some(disk), "{case}");
        assert_eq!(files.read(&root.join("build/cache")).unwrap(), Some(b"cache".to_vec()), "{case}");
    }
}
