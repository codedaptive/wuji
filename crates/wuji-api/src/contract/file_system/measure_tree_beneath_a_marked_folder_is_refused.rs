use crate::contract::FileSystemOwner;
use std::io::ErrorKind;

pub fn measure_tree_beneath_a_marked_folder_is_refused<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let root = owner.root();
    let m = root.join("m");
    let x = m.join("x");
    fs.write_whole(&x, b"abc").unwrap();
    if !owner.make_unreadable(&m) {
        eprintln!("measure_tree_beneath_a_marked_folder_is_refused: skipped, this owner cannot make a folder unreadable on this OS");
        return;
    }
    let error = fs.measure_tree(&x, &[]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
    let text = error.to_string();
    assert!(text.starts_with(&format!("{}: ", x.display())), "unexpected error: {text}");
}
