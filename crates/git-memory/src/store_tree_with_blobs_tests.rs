// codechi:test zut
use crate::test_files::TestFiles;
use std::path::Path;
use wuji_api::GitObjects;
use wuji_types::{GitError, Oid, TreeEntryKind::*};

#[test]
fn tree_with_blobs() {
    let (git, _) = TestFiles::repo();
    let [old, new] = ["old", "new"].map(|text| git.write_blob(text.as_bytes()).unwrap());
    let nested = Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let paths = ["dir/inner", "exec", "file", "link", "nested"];
    let kinds = [File, ExecutableFile, File, Link, NestedRepository];
    let tree = |ids: [&Oid; 5]| {
        let entries: Vec<_> = (0..5).map(|i| (paths[i].to_string(), kinds[i], ids[i].clone())).collect();
        git.tree_of_entries(&entries).unwrap()
    };
    let base = tree([&old, &old, &old, &old, &nested]);
    for (path, ids) in [("file", [&old, &old, &new, &old, &nested]), ("exec", [&old, &new, &old, &old, &nested])] {
        let answer = git.tree_with_blobs(&base, &[(path.into(), new.clone())]).unwrap();
        let held = paths.map(|path| git.tree_entry_kind(&answer, Path::new(path)).unwrap());
        assert_eq!(held, kinds.map(Some), "{path}");
        assert_eq!(answer, tree(ids), "{path}");
    }
    for (given, message) in [
        (vec!["link"], "link: the base tree holds a Link, not a file"),
        (vec!["nested"], "nested: the base tree holds a NestedRepository, not a file"),
        (vec!["dir"], "dir: the base tree holds a Folder, not a file"),
        (vec!["absent"], "absent: absent from the base tree"),
        (vec!["file", "file"], "file: given more than once"),
        (vec!["absent", "absent"], "absent: given more than once"),
        (vec!["link", "link"], "link: given more than once"),
        (vec!["absent", "file", "file"], "file: given more than once"),
    ] {
        let blobs: Vec<_> = given.into_iter().map(|path| (path.to_string(), new.clone())).collect();
        assert_eq!(git.tree_with_blobs(&base, &blobs), Err(GitError::refusal(vec![], message)));
    }
}
