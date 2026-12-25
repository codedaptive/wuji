// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::{FolderMoveOutcome::{Moved, Refused}, RefUpdate, TreeEntryKind::{ExecutableFile, File}};

#[test]
fn folder_move_with_receipts() {
    let old = Some("old");
    let new = Some("new");
    let edit = Some("edit");
    let blocked = Refused(vec!["p".into()]);
    for (case, base, target, (index, local), receipt, expected, staged, disk) in [
        ("already staged", old, new, (new, edit), false, Moved, new, edit),
        ("removed without retry", old, None, (None, edit), true, Moved, None, edit),
        ("staged edit", old, new, (edit, old), false, blocked.clone(), edit, old),
        ("staged deletion", old, new, (None, None), false, blocked.clone(), None, None),
        ("tracked receipt edit", old, new, (old, edit), true, blocked.clone(), old, edit),
        ("missing", old, new, (old, None), false, blocked.clone(), old, None),
        ("already deleted", old, None, (old, None), false, Moved, None, None),
        ("identical untracked", None, new, (None, new), false, Moved, new, new),
        ("untracked", None, new, (None, edit), false, blocked, None, edit),
        ("receipt", None, new, (None, edit), true, Moved, new, new),
    ] {
        let (git, files) = TestFiles::repo();
        let root = git.repo();
        let path = root.join("p");
        let tree = |text: Option<&str>| {
            let entry = text.map(|s| ("p".into(), git.write_blob(s.as_bytes()).unwrap()));
            git.tree_of_files(entry.as_slice()).unwrap()
        };
        git.set_index(root, &tree(index)).unwrap();
        if let Some(text) = local {
            files.write_whole(&path, text.as_bytes()).unwrap();
        }
        let outcome = git.folder_move_with_receipts(root, &tree(base), &tree(target), &|p| {
            receipt && p == std::path::Path::new("p")
        }).unwrap();
        assert_eq!(outcome, expected, "{case}");
        assert_eq!(git.index_tree(root).unwrap(), tree(staged), "{case}");
        assert_eq!(files.read(&path).unwrap().as_deref(), disk.map(str::as_bytes), "{case}");
    }

    let (git, files) = TestFiles::repo();
    let root = git.repo();
    let blob = git.write_blob(b"same").unwrap();
    let [plain, runnable] = [File, ExecutableFile].map(|kind| {
        git.tree_of_entries(&[("p".into(), kind, blob.clone())]).unwrap()
    });
    git.set_index(root, &plain).unwrap();
    files.write_whole(&root.join("p"), b"same").unwrap();
    assert_eq!(git.folder_move_with_receipts(root, &plain, &runnable, &|_| false), Ok(Moved), "mode only");
    assert!(files.runnable(&root.join("p")), "mode only");
    assert_eq!(files.read(&root.join("p")).unwrap().as_deref(), Some(b"same".as_slice()), "mode only");
    assert_eq!(git.tree_entry_kind(&git.index_tree(root).unwrap(), std::path::Path::new("p")),
        Ok(Some(ExecutableFile)), "mode only");

    let refused = Refused(vec!["a".into(), "z".into()]);
    let top = ["a", "z", "delete", "removed"];
    let far = ["far/a", "far/z", "far/delete", "far/removed"];
    let other = Some("other");
    for (case, local, receipt, (cone, names), outcome, tracked, added, deleted, removed) in [
        ("clean", old, None, (None, top), Moved, new, new, None, edit),
        ("blocked", edit, None, (None, top), refused.clone(), edit, None, old, None),
        ("retry", old, edit, (None, top), Moved, new, new, None, None),
        ("retry refused", edit, edit, (None, top), refused.clone(), edit, None, old, None),
        ("outside cone", edit, edit, (other, far), Moved, edit, None, old, None),
        ("top-level clean", old, None, (other, top), Moved, new, None, None, edit),
        ("top-level blocked", edit, None, (other, top), refused, edit, None, old, None),
    ] {
        let (git, files) = TestFiles::repo();
        let root = git.repo();
        let tree = |paths: &[&str], bytes: &[u8]| {
            let blob = git.write_blob(bytes).unwrap();
            git.tree_of_files(&paths.iter().map(|p| (p.to_string(), blob.clone())).collect::<Vec<_>>()).unwrap()
        };
        let [a, z, delete, removed_path] = names;
        let base = tree(&[a, z, delete, removed_path], b"old");
        let commit = git.commit_tree(&base, &[], "base", None, None).unwrap();
        let branch = "refs/heads/main".to_string();
        git.update_refs(&[RefUpdate { refname: branch.clone(), old: None, new: commit.clone() }]).unwrap();
        let index = tree(&[a, z, delete], b"old");
        let target = tree(&[a, z, "dir/receipt"], b"new");
        git.set_index(root, &index).unwrap();
        if let Some(listed) = cone {
            git.sparse_set(root, &[listed.into()]).unwrap();
        }
        for (path, text) in [(a, local), (z, local), (delete, old), (removed_path, edit), ("dir/receipt", receipt)] {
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
            (a, tracked), (z, tracked), (delete, deleted), (removed_path, removed), ("dir/receipt", added),
        ] {
            assert_eq!(files.read(&root.join(path)).unwrap().as_deref(), expected.map(str::as_bytes), "{case}: {path}");
        }
    }
}
