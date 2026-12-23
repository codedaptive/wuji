// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::{FolderMoveOutcome::{Moved, Refused}, RefUpdate};

#[test]
fn folder_move_with_receipts() {
    let old = Some("old");
    let new = Some("new");
    let edit = Some("edit");
    let refused = Refused(vec!["a".into(), "z".into()]);
    for (case, local, receipt, sparse, outcome, tracked, added, deleted, removed) in [
        ("clean", old, None, false, Moved, new, new, None, edit),
        ("blocked", edit, None, false, refused.clone(), edit, None, old, None),
        ("retry", old, edit, false, Moved, new, new, None, None),
        ("retry refused", edit, edit, false, refused, edit, None, old, None),
        ("outside sparse", edit, edit, true, Moved, edit, None, old, None),
    ] {
        let (git, files) = TestFiles::repo();
        let root = git.repo();
        let tree = |paths: &[&str], bytes: &[u8]| {
            let blob = git.write_blob(bytes).unwrap();
            git.tree_of_files(&paths.iter().map(|p| (p.to_string(), blob.clone())).collect::<Vec<_>>()).unwrap()
        };
        let base = tree(&["a", "z", "delete", "removed"], b"old");
        let commit = git.commit_tree(&base, &[], "base", None, None).unwrap();
        let branch = "refs/heads/main".to_string();
        git.update_refs(&[RefUpdate { refname: branch.clone(), old: None, new: commit.clone() }]).unwrap();
        let index = tree(&["a", "z", "delete"], b"old");
        let target = tree(&["a", "z", "dir/receipt"], b"new");
        git.set_index(root, &index).unwrap();
        if sparse {
            git.sparse_set(root, &["other".into()]).unwrap();
        }
        for (path, text) in [("a", local), ("z", local), ("delete", old), ("removed", edit), ("dir/receipt", receipt)] {
            if let Some(text) = text {
                files.write_whole(&root.join(path), text.as_bytes()).unwrap();
            }
        }
        let result = git.folder_move_with_receipts(root, &commit, &target, &|p| {
            p.ends_with("receipt") || p.ends_with("removed")
        }).unwrap();
        assert_eq!(result, outcome, "{case}");
        assert_eq!(git.head(root).unwrap(), (Some(branch), Some(commit)), "{case}");
        assert_eq!(git.index_tree(root).unwrap(), if outcome == Moved { target } else { index }, "{case}");
        for (path, expected) in [
            ("a", tracked), ("z", tracked), ("delete", deleted), ("removed", removed), ("dir/receipt", added),
        ] {
            assert_eq!(files.read(&root.join(path)).unwrap().as_deref(), expected.map(str::as_bytes), "{case}: {path}");
        }
    }
}
