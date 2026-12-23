use crate::contract::FileSystemOwner;

pub fn measure_tree_counts_what_was_written<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let root = owner.root();
    fs.write_whole(&root.join("file"), b"abc").unwrap();
    fs.write_whole(&root.join("nested/file"), b"defg").unwrap();
    assert_eq!(fs.measure_tree(root, &[]).unwrap().bytes, 7);
    fs.write_whole(&root.join("skip/file"), b"0123456789").unwrap();
    assert_eq!(fs.measure_tree(root, &[]).unwrap().bytes, 17);
    assert_eq!(fs.measure_tree(root, &["skip"]).unwrap().bytes, 7);
}
