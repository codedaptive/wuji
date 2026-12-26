use crate::contract::FileSystemOwner;
use std::io::ErrorKind;

pub fn read_beneath_a_marked_folder_is_refused<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let root = owner.root();
    let m = root.join("m");
    fs.write_whole(&m.join("f"), b"x").unwrap();
    if !owner.make_unreadable(&m) {
        eprintln!("read_beneath_a_marked_folder_is_refused: skipped, this owner cannot make a folder unreadable on this OS");
        return;
    }
    assert_eq!(fs.read(&m.join("f")).unwrap_err().kind(), ErrorKind::PermissionDenied);
}
