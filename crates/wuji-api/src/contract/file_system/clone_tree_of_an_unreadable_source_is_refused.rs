use crate::contract::FileSystemOwner;
use wuji_types::BuildDirClone;

pub fn clone_tree_of_an_unreadable_source_is_refused<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let root = owner.root();
    let parent = root.join("parent");
    let folder = root.join("folder");
    let source = parent.join("target");
    fs.create_dir_all(&folder).unwrap();
    fs.write_whole(&source.join("a"), b"outer").unwrap();
    if !owner.make_unreadable(&source) {
        eprintln!("clone_tree_of_an_unreadable_source_is_refused: skipped, this owner cannot make a folder unreadable on this OS");
        return;
    }
    assert!(matches!(fs.clone_tree(&parent, &folder, "target"), BuildDirClone::Refused { dir, .. } if dir == "target"));
    assert!(fs.entry(&folder.join("target")).unwrap().is_none());
}
