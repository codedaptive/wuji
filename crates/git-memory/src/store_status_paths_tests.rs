// codechi:test zut
use crate::test_files::TestFiles;
use std::path::Path;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::{GitError, RefUpdate, StatusPaths, TreeEntryKind::{ExecutableFile, File, Link}};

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
    files.make_link(Path::new("src/a"), &root.join("link"));
    assert_eq!(git.status_paths(root).unwrap(), StatusPaths {
        untracked: vec!["link".into()], ..Default::default()
    }, "nested folder and link");
    files.remove_file(&root.join("link")).unwrap();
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
    for (label, head, index, text, disk, changed) in [
        #[cfg(unix)]
        ("exec bit dropped on disk", ExecutableFile, ExecutableFile, "base", Some(File), true),
        ("exec bit staged", File, ExecutableFile, "base", None, true),
        ("file replaced by a link", File, File, "base", Some(Link), true),
        #[cfg(unix)]
        ("link as written", Link, Link, "src/a", None, false),
        #[cfg(unix)]
        ("plain file holding the link's text", Link, Link, "src/a", Some(File), true),
        #[cfg(unix)]
        ("executable as written", ExecutableFile, ExecutableFile, "base", None, false),
    ] {
        let (git, files) = TestFiles::repo();
        let root = git.repo();
        let blob = git.write_blob(text.as_bytes()).unwrap();
        let tree = |kind| git.tree_of_entries(&[("a".into(), kind, blob.clone())]).unwrap();
        let commit = git.commit_tree(&tree(head), &[], "base", None, None).unwrap();
        git.update_refs(&[RefUpdate { refname: "refs/heads/main".into(), old: None, new: commit }]).unwrap();
        git.write_blob_paths(root, &tree(index), &["a".into()]).unwrap();
        let path = root.join("a");
        match disk {
            Some(Link) => {
                files.remove_file(&path).unwrap();
                files.make_link(Path::new(text), &path);
            }
            Some(_) => files.write_whole(&path, text.as_bytes()).unwrap(),
            None => {}
        }
        assert_eq!(git.status_paths(root).unwrap(), StatusPaths {
            changed: if changed { vec!["a".into()] } else { vec![] }, ..Default::default()
        }, "{label}");
    }
}
