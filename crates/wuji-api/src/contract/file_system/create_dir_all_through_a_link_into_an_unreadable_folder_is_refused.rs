use crate::contract::FileSystemOwner;
use std::io::ErrorKind;
use wuji_types::FsEntryKind;

pub fn create_dir_all_through_a_link_into_an_unreadable_folder_is_refused<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let root = owner.root();
    let folder = root.join("m");
    let link = root.join("l");
    fs.create_dir_all(&folder).unwrap();
    if !owner.make_unreadable(&folder) {
        eprintln!("create_dir_all_through_a_link_into_an_unreadable_folder_is_refused: skipped, this owner cannot make a folder unreadable on this OS");
        return;
    }
    owner.make_link(&folder, &link);
    assert_eq!(fs.create_dir_all(&link.join("new")).map_err(|e| e.kind()), Err(ErrorKind::PermissionDenied));
    assert_eq!(fs.entry(&link).unwrap().map(|e| e.kind), Some(FsEntryKind::Link), "the link is left as it was");
}
