// codechi:test zut
use crate::test_files::TestFiles;
use std::path::Path;
use wuji_api::GitObjects;
use wuji_types::{Oid, TreeEntryKind::{self, *}};

#[test]
fn tree_with_paths_answered() {
    let (git, _) = TestFiles::repo();
    let [old, new] = ["old", "new"].map(|text| git.write_blob(text.as_bytes()).unwrap());
    let paths = ["exec", "file", "link", "plain"];
    let tree = |held: [(TreeEntryKind, &Oid); 4]| {
        let entries: Vec<_> = paths.iter().zip(held)
            .map(|(path, (kind, id))| (path.to_string(), kind, id.clone())).collect();
        git.tree_of_entries(&entries).unwrap()
    };
    let base = tree([(ExecutableFile, &old), (File, &old), (Link, &old), (File, &old)]);
    let from = tree([(ExecutableFile, &new), (File, &new), (Link, &new), (ExecutableFile, &old)]);
    for (path, expected) in [
        ("file", [(ExecutableFile, &old), (File, &new), (Link, &old), (File, &old)]),
        ("exec", [(ExecutableFile, &new), (File, &old), (Link, &old), (File, &old)]),
        ("link", [(ExecutableFile, &old), (File, &old), (Link, &new), (File, &old)]),
        ("plain", [(ExecutableFile, &old), (File, &old), (Link, &old), (ExecutableFile, &old)]),
    ] {
        let answer = git.tree_with_paths_answered(&base, &from, &[path.into()]).unwrap();
        let held = paths.map(|path| git.tree_entry_kind(&answer, Path::new(path)).unwrap());
        assert_eq!(held, expected.map(|(kind, _)| Some(kind)), "{path}");
        assert_eq!(answer, tree(expected), "{path}");
    }
}
