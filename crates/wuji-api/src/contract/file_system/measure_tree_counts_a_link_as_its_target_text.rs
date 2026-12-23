use crate::contract::FileSystemOwner;
use std::path::Path;

pub fn measure_tree_counts_a_link_as_its_target_text<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let root = owner.root();
    let link = root.join("link");
    fs.write_whole(&root.join("file"), b"abc").unwrap();
    owner.make_link(Path::new("file"), &link);
    assert_eq!(fs.measure_tree(&link, &[]).unwrap().bytes, 4);
    assert_eq!(fs.measure_tree(root, &[]).unwrap().bytes, 7);
}
