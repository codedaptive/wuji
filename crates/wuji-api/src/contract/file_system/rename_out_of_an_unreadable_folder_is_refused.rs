use crate::contract::FileSystemOwner;
use std::io::ErrorKind;
use wuji_types::FsEntryKind;

pub fn rename_out_of_an_unreadable_folder_is_refused<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let root = owner.root();
    let folder = root.join("m");
    let source = folder.join("f");
    let dest = root.join("f");
    fs.write_whole(&source, b"x").unwrap();
    if !owner.make_unreadable(&folder) {
        eprintln!("rename_out_of_an_unreadable_folder_is_refused: skipped, this owner cannot make a folder unreadable on this OS");
        return;
    }
    assert_eq!(fs.rename(&source, &dest).map_err(|e| e.kind()), Err(ErrorKind::PermissionDenied), "rename out");
    assert_eq!(fs.entry(&dest).unwrap(), None, "rename out: destination");
    assert_eq!(fs.entry(&folder).unwrap().unwrap().kind, FsEntryKind::Folder, "rename out: source folder");
}
