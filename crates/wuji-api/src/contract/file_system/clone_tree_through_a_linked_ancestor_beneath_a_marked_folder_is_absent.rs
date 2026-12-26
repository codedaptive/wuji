use crate::contract::FileSystemOwner;
use wuji_types::BuildDirClone;

pub fn clone_tree_through_a_linked_ancestor_beneath_a_marked_folder_is_absent<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let root = owner.root();
    let m = root.join("m");
    let folder = root.join("folder");
    fs.create_dir_all(&folder).unwrap();
    fs.write_whole(&root.join("out").join("x").join("a"), b"outer").unwrap();
    fs.create_dir_all(&m).unwrap();
    owner.make_link(&root.join("out"), &m.join("l"));
    if !owner.make_unreadable(&m) {
        eprintln!("clone_tree_through_a_linked_ancestor_beneath_a_marked_folder_is_absent: skipped, this owner cannot make a folder unreadable on this OS");
        return;
    }
    assert_eq!(fs.clone_tree(root, &folder, "m/l/x"), BuildDirClone::Absent { dir: "m/l/x".into() });
    assert!(fs.entry(&folder.join("m")).unwrap().is_none());
}
