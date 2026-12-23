// codechi:test zut
use crate::Memory;
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::BuildDirClone;

#[test]
fn clone_tree_copies_files_not_links() {
    let m = Memory::new();
    m.write_whole(Path::new("/p/build/a"), b"one").unwrap();
    m.make_link(Path::new("a"), Path::new("/p/build/link"));
    for (dir, folder) in [("build", "/d"), ("build/a", "/f")] {
        let result = m.clone_tree(Path::new("/p"), Path::new(folder), dir);
        assert_eq!(result, BuildDirClone::Copied { dir: dir.into() });
        assert_eq!(m.read(&Path::new(folder).join("build/a")).unwrap().unwrap(), b"one");
        assert_eq!(m.entry(&Path::new(folder).join("build/link")).unwrap(), None);
    }
}
