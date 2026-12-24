// codechi:test zut
use crate::{test_files::TestFiles, GitMemory};
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRepo};
use wuji_types::{Exclude, GitError};

#[test]
fn snapshot_tree_excluding() {
    let (git, files) = TestFiles::repo();
    let root = git.repo();
    let tree = |entries: &[(&str, &str)]| {
        git.tree_of_files(&entries.iter().map(|(path, text)| {
            (path.to_string(), git.write_blob(text.as_bytes()).unwrap())
        }).collect::<Vec<_>>()).unwrap()
    };
    let base = tree(&[("dir/a", "base"), ("far/x", "saved"), ("gone", "deleted"), ("outside", "saved")]);
    git.set_index(root, &base).unwrap();
    git.sparse_set(root, &["dir".into(), "gone".into()]).unwrap();
    for (path, bytes) in [("dir/a", "edit"), ("dir/b", "new"), ("far/x", "local"), ("outside", "local")] {
        files.write_whole(&root.join(path), bytes.as_bytes()).unwrap();
    }
    for (exclude, expected) in [
        (vec![], tree(&[("dir/a", "edit"), ("dir/b", "new"), ("far/x", "saved"), ("outside", "local")])),
        (vec![Exclude::Folder("dir".into())], tree(&[("dir/a", "base"), ("far/x", "saved"), ("outside", "local")])),
        (vec![Exclude::Path("dir/a".into())], tree(&[("dir/a", "base"), ("dir/b", "new"), ("far/x", "saved"), ("outside", "local")])),
        (vec![Exclude::Path("dir".into())], tree(&[("dir/a", "edit"), ("dir/b", "new"), ("far/x", "saved"), ("outside", "local")])),
    ] {
        assert_eq!(git.snapshot_tree_excluding(&base, &exclude), Ok(expected), "{exclude:?}");
        assert_eq!(git.index_tree(root).unwrap(), base);
        assert_eq!(git.head(root).unwrap().1, None);
    }
    {
        let (git, files) = TestFiles::repo();
        let root = git.repo();
        let tree = |entries: &[(&str, &str)]| {
            git.tree_of_files(&entries.iter().map(|(path, text)| {
                (path.to_string(), git.write_blob(text.as_bytes()).unwrap())
            }).collect::<Vec<_>>()).unwrap()
        };
        let base = tree(&[("src/a", "base"), ("src/deep/c", "base"), ("far/x", "saved")]);
        git.set_index(root, &base).unwrap();
        git.sparse_set(root, &["src/deep".into()]).unwrap();
        for (path, bytes) in [("src/a", "edit"), ("src/deep/c", "edit"), ("far/x", "local")] {
            files.write_whole(&root.join(path), bytes.as_bytes()).unwrap();
        }
        let expected = tree(&[("src/a", "edit"), ("src/deep/c", "edit"), ("far/x", "saved")]);
        assert_eq!(git.snapshot_tree_excluding(&base, &[]), Ok(expected));
    }
    let cases: [(&str, &[(&str, &str)], &[(&str, &str)], Option<&str>, &[&str], &[(&str, &str)]); 4] = [
        ("nested folders", &[], &[("a/build/out/x", "no"), ("a/build/outer/x", "yes"),
            ("build/out/y", "no")], Some("build/out"), &[], &[("a/build/outer/x", "yes")]),
        ("file named folder", &[], &[("skip", "yes")], Some("skip"), &[], &[("skip", "yes")]),
        ("base held under folder", &[("a/build/out/x", "base")], &[("a/build/out/x", "edit")],
            Some("build/out"), &[], &[("a/build/out/x", "base")]),
        ("ignored untracked and tracked", &[("tracked", "base")], &[("ignored/x", "no"),
            ("tracked", "edit")], None, &["ignored", "tracked"], &[("tracked", "edit")]),
    ];
    for (name, base_files, working, excluded, ignored, expected_files) in cases {
        let (git, files) = TestFiles::repo();
        let root = git.repo();
        let tree = |entries: &[(&str, &str)]| {
            git.tree_of_files(&entries.iter().map(|(path, text)| {
                (path.to_string(), git.write_blob(text.as_bytes()).unwrap())
            }).collect::<Vec<_>>()).unwrap()
        };
        let base = tree(base_files);
        git.set_index(root, &base).unwrap();
        for (path, text) in working {
            files.write_whole(&root.join(path), text.as_bytes()).unwrap();
        }
        for path in ignored {
            git.mark_ignored(root, path).unwrap();
        }
        let excludes = excluded.into_iter().map(|path| Exclude::Folder(path.into())).collect::<Vec<_>>();
        assert_eq!(git.snapshot_tree_excluding(&base, &excludes), Ok(tree(expected_files)), "{name}");
    }
    for bad in ["", "a/./b", "../a", "/a", "a/", "a//b", "a\0b"] {
        let error = git.snapshot_tree_excluding(&base, &[Exclude::Folder(bad.into())]).unwrap_err();
        assert_eq!(error, GitError::refusal(vec![], format!("invalid exclude: {bad}")));
    }
    assert_eq!(GitMemory::new(root).snapshot_tree_excluding(&base, &[]),
        Err(GitError::refusal(vec![], "git-memory holds no files: snapshot_tree_excluding needs a FileSystem")));
}
