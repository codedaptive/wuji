// codechi:test zut
use crate::test_files::TestFiles;
use std::path::Path;
use wuji_api::{FileSystem, GitRepo};
use wuji_types::TreeEntryKind::{ExecutableFile, File, Link};

#[test]
fn walk_folder() {
    let (git, files) = TestFiles::repo();
    use crate::walk_folder::walk_folder;
    let dir = git.repo();
    assert!(walk_folder(files.as_ref(), dir, &[], &[]).unwrap().is_empty());
    for path in [".git/config", "one/sub/a", "one/b", "onex/c", "x/.git", "skip", "root",
        "a/build/out/x", "a/build/outer/x", "c/build/out"] {
        files.write_whole(&dir.join(path), path.as_bytes()).unwrap();
    }
    for (skip, folders, expected) in [
        (vec!["one", "skip"], vec![], vec!["onex/c", "x/.git", "root", "a/build/out/x",
            "a/build/outer/x", "c/build/out"]),
        (vec![], vec!["build/out"], vec!["one/sub/a", "one/b", "onex/c", "x/.git", "skip", "root",
            "a/build/outer/x", "c/build/out"]),
    ] {
        let skip = skip.iter().map(|path| (*path).to_string()).collect::<Vec<_>>();
        let folders = folders.iter().map(|path| (*path).to_string()).collect::<Vec<_>>();
        let expected = expected.iter().map(|path| {
            (path.to_string(), (cfg!(unix).then_some(File), path.as_bytes().to_vec()))
        }).collect();
        assert_eq!(walk_folder(files.as_ref(), dir, &skip, &folders).unwrap(), expected, "{folders:?}");
    }
    let (git, files) = TestFiles::repo();
    let dir = git.repo();
    files.write_whole(&dir.join("sub/plain"), b"text").unwrap();
    files.write_whole_executable(&dir.join("sub/tool"), b"run").unwrap();
    for (target, link) in [("sub/tool", "to-file"), ("sub", "to-folder"), ("absent", "to-nothing"),
        ("sub\\tool", "back-slashed")] {
        files.make_link(Path::new(target), &dir.join(link));
    }
    let walked = walk_folder(files.as_ref(), dir, &[], &[]).unwrap();
    assert_eq!(walked.len(), 6, "{walked:?}");
    for (path, kind, bytes) in [
        ("sub/plain", cfg!(unix).then_some(File), "text"),
        ("sub/tool", cfg!(unix).then_some(ExecutableFile), "run"),
        ("to-file", Some(Link), "sub/tool"),
        ("to-folder", Some(Link), "sub"),
        ("to-nothing", Some(Link), "absent"),
        ("back-slashed", Some(Link), if cfg!(unix) { "sub\\tool" } else { "sub/tool" }),
    ] {
        assert_eq!(walked.get(path), Some(&(kind, bytes.as_bytes().to_vec())), "{path}");
    }
}
