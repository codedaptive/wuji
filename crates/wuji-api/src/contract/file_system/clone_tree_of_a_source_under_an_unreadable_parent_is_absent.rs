use crate::contract::FileSystemOwner;
use wuji_types::BuildDirClone;

pub fn clone_tree_of_a_source_under_an_unreadable_parent_is_absent<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let root = owner.root();
    let parent = root.join("parent");
    let folder = root.join("folder");
    fs.create_dir_all(&folder).unwrap();
    fs.write_whole(&parent.join("target").join("a"), b"outer").unwrap();
    if !owner.make_unreadable(&parent) {
        eprintln!("clone_tree_of_a_source_under_an_unreadable_parent_is_absent: skipped, this owner cannot make a folder unreadable on this OS");
        return;
    }
    assert_eq!(fs.clone_tree(&parent, &folder, "target"), BuildDirClone::Absent { dir: "target".into() });
    assert!(fs.entry(&folder.join("target")).unwrap().is_none());
}
