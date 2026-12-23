use crate::contract::FileSystemOwner;

pub fn list_of_a_folder_after_its_last_file_goes_is_empty<O: FileSystemOwner>(make: impl Fn() -> O) {
    let owner = make();
    let fs = owner.file_system();
    let folder = owner.root().join("dir");
    let file = folder.join("file");
    fs.write_whole(&file, b"data").unwrap();
    assert!(fs.remove_file(&file).unwrap());
    assert_eq!(fs.list(&folder).unwrap(), Some(vec![]));
}
