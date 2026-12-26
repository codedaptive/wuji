// codechi:test zut
use crate::{test_files::TestFiles, GitMemory};
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRepo};
use wuji_types::{Exclude, GitError, TreeEntryKind};

type Files<'a> = &'a [(&'a str, &'a str)];
type Case<'a> = (&'a str, Files<'a>, Files<'a>, Option<&'a str>, &'a [&'a str], Files<'a>);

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
    git.sparse_set(root, &["dir".into()]).unwrap();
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
    let cases: [Case; 4] = [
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
    #[cfg(unix)]
    {
        use wuji_types::TreeEntryKind::{ExecutableFile, File, Link};
        let (git, files) = TestFiles::repo();
        let root = git.repo();
        let tree = |entries: &[(&str, TreeEntryKind, &str)]| {
            git.tree_of_entries(&entries.iter().map(|(path, kind, text)| {
                (path.to_string(), *kind, git.write_blob(text.as_bytes()).unwrap())
            }).collect::<Vec<_>>()).unwrap()
        };
        let base = tree(&[("dir/link", Link, "tool"), ("dir/tool", ExecutableFile, "base"),
            ("dir/held/tool", ExecutableFile, "base"), ("far/tool", ExecutableFile, "saved")]);
        git.set_index(root, &base).unwrap();
        git.sparse_set(root, &["dir".into()]).unwrap();
        files.make_link(std::path::Path::new("tool"), &root.join("dir/link"));
        for (path, text) in [("dir/tool", "edit"), ("dir/new", "new")] {
            files.write_whole_executable(&root.join(path), text.as_bytes()).unwrap();
        }
        for path in ["dir/held/tool", "dir/plain", "far/tool"] {
            files.write_whole(&root.join(path), b"local").unwrap();
        }
        assert_eq!(git.snapshot_tree_excluding(&base, &[Exclude::Folder("held".into())]), Ok(tree(&[
            ("dir/link", Link, "tool"), ("dir/tool", ExecutableFile, "edit"), ("dir/new", ExecutableFile, "new"),
            ("dir/plain", File, "local"), ("dir/held/tool", ExecutableFile, "base"),
            ("far/tool", ExecutableFile, "saved"),
        ])), "kinds");
    }
    for (case, text) in [
        ("plain file holding the link's target bytes", "target"),
        ("plain file holding other bytes than the link", "other"),
    ] {
        let kind = if cfg!(unix) { TreeEntryKind::File } else { TreeEntryKind::Link };
        let (git, files) = TestFiles::repo();
        let root = git.repo();
        let tree = |kind, text: &str| {
            git.tree_of_entries(&[("link".into(), kind, git.write_blob(text.as_bytes()).unwrap())]).unwrap()
        };
        let base = tree(TreeEntryKind::Link, "target");
        git.set_index(root, &base).unwrap();
        files.write_whole(&root.join("link"), text.as_bytes()).unwrap();
        assert_eq!(git.snapshot_tree_excluding(&base, &[]), Ok(tree(kind, text)), "{case}");
    }
    {
        let (git, files) = TestFiles::repo();
        let root = git.repo();
        let tree = |text: &str| {
            git.tree_of_entries(&[("link".into(), TreeEntryKind::Link, git.write_blob(text.as_bytes()).unwrap())]).unwrap()
        };
        let base = tree("x");
        git.set_index(root, &base).unwrap();
        files.make_link(std::path::Path::new("a\\b"), &root.join("link"));
        let expected = tree(if cfg!(unix) { "a\\b" } else { "a/b" });
        assert_eq!(git.snapshot_tree_excluding(&base, &[]), Ok(expected), "a link whose target holds a backslash");
    }
    for bad in ["", "a/./b", "../a", "/a", "a/", "a//b", "a\0b"] {
        let error = git.snapshot_tree_excluding(&base, &[Exclude::Folder(bad.into())]).unwrap_err();
        assert_eq!(error, GitError::refusal(vec![], format!("invalid exclude: {bad}")));
    }
    assert_eq!(GitMemory::new(root).snapshot_tree_excluding(&base, &[]),
        Err(GitError::refusal(vec![], "git-memory holds no files: snapshot_tree_excluding needs a FileSystem")));
}
