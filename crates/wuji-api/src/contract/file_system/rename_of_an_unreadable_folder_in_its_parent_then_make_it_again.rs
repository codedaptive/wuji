use crate::contract::FileSystemOwner;
use wuji_types::FsEntryKind;

pub fn rename_of_an_unreadable_folder_in_its_parent_then_make_it_again<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let root = owner.root();
    let folder = root.join("m");
    let moved = root.join("m2");
    fs.write_whole(&folder.join("f"), b"x").unwrap();
    if !owner.make_unreadable(&folder) {
        eprintln!("rename_of_an_unreadable_folder_in_its_parent_then_make_it_again: skipped, this owner cannot make a folder unreadable on this OS");
        return;
    }
    fs.rename(&folder, &moved).expect("rename within parent");
    assert_eq!(fs.entry(&folder).unwrap(), None, "rename within parent: source");
    assert_eq!(fs.entry(&moved).unwrap().unwrap().kind, FsEntryKind::Folder, "rename within parent: destination");
    fs.create_dir(&folder).expect("recreate source folder");
    fs.write_whole(&folder.join("g"), b"abc").expect("write in recreated folder");
    assert_eq!(fs.measure_tree(&folder, &[]).unwrap().bytes, 3, "measure recreated folder");
}
