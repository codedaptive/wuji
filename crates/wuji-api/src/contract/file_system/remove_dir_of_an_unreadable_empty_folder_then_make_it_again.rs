use crate::contract::FileSystemOwner;

pub fn remove_dir_of_an_unreadable_empty_folder_then_make_it_again<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let folder = owner.root().join("m");
    fs.create_dir_all(&folder).unwrap();
    if !owner.make_unreadable(&folder) {
        eprintln!("remove_dir_of_an_unreadable_empty_folder_then_make_it_again: skipped, this owner cannot make a folder unreadable on this OS");
        return;
    }
    fs.remove_dir(&folder).unwrap();
    assert!(fs.entry(&folder).unwrap().is_none());
    fs.create_dir(&folder).unwrap();
    fs.write_whole(&folder.join("f"), b"abc").unwrap();
    assert_eq!(fs.measure_tree(&folder, &[]).unwrap().bytes, 3);
}
