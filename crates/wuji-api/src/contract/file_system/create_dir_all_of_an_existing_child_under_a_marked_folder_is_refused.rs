use crate::contract::FileSystemOwner;
use std::io::ErrorKind;

pub fn create_dir_all_of_an_existing_child_under_a_marked_folder_is_refused<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let root = owner.root();
    let m = root.join("m");
    fs.create_dir_all(&m.join("x")).unwrap();
    if !owner.make_unreadable(&m) {
        eprintln!("create_dir_all_of_an_existing_child_under_a_marked_folder_is_refused: skipped, this owner cannot make a folder unreadable on this OS");
        return;
    }
    assert_eq!(fs.create_dir_all(&m.join("x")).map_err(|e| e.kind()), Err(ErrorKind::PermissionDenied));
}
