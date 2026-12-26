use crate::contract::FileSystemOwner;
use std::io::ErrorKind;
use wuji_types::FsEntryKind;

pub fn rename_of_an_unreadable_folder_to_another_parent_is_refused<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let root = owner.root();
    let source = root.join("a/m");
    let dest = root.join("b/m");
    fs.write_whole(&source.join("f"), b"x").unwrap();
    fs.create_dir_all(&root.join("b")).unwrap();
    if !owner.make_unreadable(&source) {
        eprintln!("rename_of_an_unreadable_folder_to_another_parent_is_refused: skipped, this owner cannot make a folder unreadable on this OS");
        return;
    }
    assert_eq!(fs.rename(&source, &dest).map_err(|e| e.kind()), Err(ErrorKind::PermissionDenied));
    assert_eq!(fs.entry(&source).unwrap().unwrap().kind, FsEntryKind::Folder);
    assert!(fs.entry(&dest).unwrap().is_none());
}
