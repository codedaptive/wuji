use crate::contract::FileSystemOwner;
use wuji_types::TreeSize;

pub fn measure_tree_newest_is_the_newest_entry<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let root = owner.root();
    let empty = root.join("empty");
    assert_eq!(fs.measure_tree(&empty, &[]).unwrap(), TreeSize { bytes: 0, newest: None });
    fs.create_dir_all(&empty).unwrap();
    assert_eq!(fs.measure_tree(&empty, &[]).unwrap().newest, None);
    fs.remove_tree(&empty).unwrap();

    let one = root.join("one");
    let two = root.join("two");
    fs.write_whole(&one, b"a").unwrap();
    fs.write_whole(&two, b"b").unwrap();
    let first = fs.measure_tree(&one, &[]).unwrap().newest.unwrap();
    let second = fs.measure_tree(&two, &[]).unwrap().newest.unwrap();
    assert_eq!(fs.measure_tree(root, &[]).unwrap().newest, Some(first.max(second)));
}
