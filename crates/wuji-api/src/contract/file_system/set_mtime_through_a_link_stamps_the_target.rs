use crate::contract::FileSystemOwner;
use std::path::Path;

pub fn set_mtime_through_a_link_stamps_the_target<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let root = owner.root();
    let link = root.join("link");
    fs.write_whole(&root.join("file"), b"abc").unwrap();
    owner.make_link(Path::new("file"), &link);
    owner.set_mtime(&link, 1_900_000_000);
    assert_eq!(fs.measure_tree(&root.join("file"), &[]).unwrap().newest, Some(1_900_000_000));
}
