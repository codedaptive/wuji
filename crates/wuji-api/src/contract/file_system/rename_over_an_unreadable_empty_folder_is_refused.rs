use crate::contract::FileSystemOwner;
use std::io::ErrorKind;
use wuji_types::FsEntryKind;

pub fn rename_over_an_unreadable_empty_folder_is_refused<O: FileSystemOwner>(make: impl Fn() -> O) {
    if !cfg!(target_os = "macos") {
        eprintln!("rename_over_an_unreadable_empty_folder_is_refused: skipped, the refusal is pinned on macOS only");
        return;
    }
    let owner = make();
    let fs = owner.file_system();
    let root = owner.root();
    let source = root.join("src");
    let dest = root.join("dst");
    fs.write_whole(&source.join("f"), b"new").unwrap();
    fs.create_dir_all(&dest).unwrap();
    if !owner.make_unreadable(&dest) {
        eprintln!("rename_over_an_unreadable_empty_folder_is_refused: skipped, this owner cannot make a folder unreadable on this OS");
        return;
    }
    assert_eq!(fs.rename(&source, &dest).map_err(|e| e.kind()), Err(ErrorKind::PermissionDenied));
    assert_eq!(fs.read(&source.join("f")).unwrap(), Some(b"new".to_vec()));
    assert_eq!(fs.entry(&dest).unwrap().unwrap().kind, FsEntryKind::Folder);
    let error = fs.measure_tree(root, &[]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
    assert!(error.to_string().starts_with(&format!("{}: ", dest.display())), "unexpected error: {error}");
}
