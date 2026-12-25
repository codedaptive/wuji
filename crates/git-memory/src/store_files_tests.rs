// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::GitObjects;
use wuji_types::TreeEntryKind::*;

#[test]
fn files() {
    let (git, _) = TestFiles::repo();
    let [file, exec, link, inner] =
        ["file", "exec", "link", "inner"].map(|text| git.write_blob(text.as_bytes()).unwrap());
    let tree = git.tree_of_entries(&[
        ("file".into(), File, file.clone()),
        ("exec".into(), ExecutableFile, exec.clone()),
        ("link".into(), Link, link.clone()),
        ("dir/sub/inner".into(), File, inner.clone()),
    ]).unwrap();
    let found = git.lock().files(&tree).unwrap();
    for (path, id) in [("file", &file), ("exec", &exec), ("link", &link), ("dir/sub/inner", &inner)] {
        assert_eq!(found.get(path), Some(id), "{path}");
    }
    assert_eq!(found.len(), 4, "{found:?}");
}
