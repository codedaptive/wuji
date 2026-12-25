use crate::contract::FileSystemOwner;
use std::io::ErrorKind;

pub fn measure_tree_names_an_unreadable_entry<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let root = owner.root();
    let tree = root.join("tree");
    let sub = tree.join("sub");
    let other = root.join("other");
    fs.write_whole(&sub.join("file"), b"abc").unwrap();
    fs.write_whole(&tree.join("top"), b"hello").unwrap();
    fs.write_whole(&other.join("file"), b"xyz").unwrap();
    assert_eq!(fs.measure_tree(&tree, &[]).unwrap().bytes, 8);

    if !owner.make_unreadable(&sub) {
        eprintln!("measure_tree_names_an_unreadable_entry: skipped, this owner cannot make a folder unreadable on this OS");
        return;
    }

    let error = fs.measure_tree(&tree, &[]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
    let text = error.to_string();
    assert!(text.starts_with(&format!("{}: ", sub.display())), "unexpected error: {text}");
    assert_eq!(fs.measure_tree(&other, &[]).unwrap().bytes, 3);
}
