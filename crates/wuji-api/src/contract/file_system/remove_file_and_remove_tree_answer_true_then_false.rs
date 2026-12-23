use crate::contract::FileSystemOwner;

pub fn remove_file_and_remove_tree_answer_true_then_false<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let file = owner.root().join("file");
    fs.write_whole(&file, b"data").unwrap();
    assert!(fs.remove_file(&file).unwrap());
    assert!(!fs.remove_file(&file).unwrap());

    let tree = owner.root().join("tree");
    fs.create_dir_all(&tree.join("subfolder")).unwrap();
    fs.write_whole(&tree.join("file"), b"data").unwrap();
    assert!(fs.remove_tree(&tree).unwrap());
    assert!(!fs.remove_tree(&tree).unwrap());
    assert_eq!(fs.entry(&tree).unwrap(), None);
}
