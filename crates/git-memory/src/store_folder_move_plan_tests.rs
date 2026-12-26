// codechi:test zut
use crate::test_files::TestFiles;
use std::path::{Path, PathBuf};
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRepo};
use wuji_types::TreeEntryKind::{self, ExecutableFile, File};

#[test]
fn folder_move_plan() {
    for (case, base, runnable, written) in [
        ("mode-only change", Some(File), false, true),
        #[cfg(unix)]
        ("untracked same bytes, other mode", None, false, false),
        ("untracked same bytes, same mode", None, true, true),
    ] {
        let (git, files) = TestFiles::repo();
        let root = git.repo();
        let blob = git.write_blob(b"same").unwrap();
        let tree = |kind: Option<TreeEntryKind>| {
            let entry = kind.map(|kind| ("p".to_string(), kind, blob.clone()));
            git.tree_of_entries(entry.as_slice()).unwrap()
        };
        let (old, new) = (tree(base), tree(Some(ExecutableFile)));
        git.set_index(root, &old).unwrap();
        let path = root.join("p");
        if runnable {
            files.write_whole_executable(&path, b"same").unwrap();
        } else {
            files.write_whole(&path, b"same").unwrap();
        }
        let plan = git.lock().folder_move_plan(files.as_ref(), root, &old, &new, &|_| false).unwrap();
        let (writes, refused) = if written {
            (vec![("p".to_string(), Some((ExecutableFile, blob.clone())))], vec![])
        } else {
            (vec![], vec![PathBuf::from("p")])
        };
        assert_eq!(plan.writes, writes, "{case}");
        assert_eq!(plan.refused, refused, "{case}");
    }

    #[cfg(unix)]
    {
        let case = "plain file replacing a tracked link with the same target bytes";
        let (git, files) = TestFiles::repo();
        let root = git.repo();
        let [old, new] = ["target", "other"].map(|text| {
            git.tree_of_entries(&[("l".into(), TreeEntryKind::Link, git.write_blob(text.as_bytes()).unwrap())]).unwrap()
        });
        git.set_index(root, &old).unwrap();
        files.write_whole(&root.join("l"), b"target").unwrap();
        let plan = git.lock().folder_move_plan(files.as_ref(), root, &old, &new, &|_| false).unwrap();
        assert!(plan.writes.is_empty(), "{case}");
        assert_eq!(plan.refused, [PathBuf::from("l")], "{case}");
    }

    {
        let case = "a tracked slash link read back with a backslash";
        let (git, files) = TestFiles::repo();
        let root = git.repo();
        let [old, new] = ["a/b", "other"].map(|text| {
            git.tree_of_entries(&[("l".into(), TreeEntryKind::Link, git.write_blob(text.as_bytes()).unwrap())]).unwrap()
        });
        git.set_index(root, &old).unwrap();
        files.make_link(Path::new("a\\b"), &root.join("l"));
        let plan = git.lock().folder_move_plan(files.as_ref(), root, &old, &new, &|_| false).unwrap();
        let (writes, refused) = if cfg!(unix) {
            (vec![], vec![PathBuf::from("l")])
        } else {
            (vec![("l".to_string(), Some((TreeEntryKind::Link, git.write_blob(b"other").unwrap())))], vec![])
        };
        assert_eq!(plan.writes, writes, "{case}");
        assert_eq!(plan.refused, refused, "{case}");
    }
}
