use crate::contract::FileSystemOwner;
use std::io::ErrorKind;
use wuji_types::FsEntryKind;

pub fn create_dir_makes_one_new_level<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let folder = owner.root().join("folder");
    assert_eq!(fs.create_dir(&folder.join("child")).unwrap_err().kind(), ErrorKind::NotFound);
    fs.create_dir(&folder).unwrap();
    assert_eq!(fs.entry(&folder).unwrap().unwrap().kind, FsEntryKind::Folder);
    assert_eq!(fs.create_dir(&folder).unwrap_err().kind(), ErrorKind::AlreadyExists);
}
