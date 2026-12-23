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

    let late = root.join("late");
    let early = root.join("early");
    fs.write_whole(&late, b"a").unwrap();
    fs.write_whole(&early, b"b").unwrap();
    owner.set_mtime(&late, 1_900_000_100);
    owner.set_mtime(&early, 1_900_000_000);
    assert_eq!(fs.measure_tree(&late, &[]).unwrap().newest, Some(1_900_000_100));
    assert_eq!(fs.measure_tree(&early, &[]).unwrap().newest, Some(1_900_000_000));
    assert_eq!(fs.measure_tree(root, &[]).unwrap().newest, Some(1_900_000_100));
}
